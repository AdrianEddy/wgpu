//! A lost device's swapchain is destroyed on a thread of its own, which a driver can hold for good.

use alloc::vec::Vec;
use core::time::Duration;
use std::thread;

use ash::vk;

use crate::vulkan::call_log::{self, Kind};
use crate::{Device as _, Surface as _};

/// On each adapter, a live device's swapchain is destroyed where its surface is unconfigured, as is
/// one whose device couldn't be asked whether it is alive: the next one follows at once, for the
/// same window.
///
/// A lost device's isn't, though the application has submitted nothing since the loss, whichever
/// call tells of it: the question's submission, or the state of an earlier question's fence.
/// Unconfiguring, configuring and dropping the surface, the queue and the device all return while
/// the driver holds the destruction. Once it lets go, the device is destroyed behind the
/// swapchain.
#[test]
fn a_lost_devices_swapchain_is_destroyed_on_a_thread_of_its_own() {
    let _one = super::ONE_AT_A_TIME.lock().unwrap();
    call_log::destroy_lost_swapchains_apart(true);
    for (nth, by_fence_status) in (0..).flat_map(|nth| [(nth, false), (nth, true)]) {
        let flags = wgt::InstanceFlags::empty();
        let Some((instance, surface)) = super::headless_instance(flags) else {
            break;
        };
        let Some((exposed, caps)) = super::adapters(&instance, &surface).into_iter().nth(nth)
        else {
            break;
        };
        let (device, queue) = super::open(&exposed.adapter);
        let config = super::config(&caps);
        // SAFETY: The device's own fence.
        let fence = unsafe { device.create_fence() }.unwrap();
        let destructions = || {
            let mut calls = call_log::take().calls;
            calls.retain(|call| matches!(call.kind, Kind::DestroySwapchain | Kind::DestroyDevice));
            calls
        };
        destructions();

        // SAFETY: Each call meets wgpu-hal's requirements: every submission completes before the
        // surface is unconfigured. The device isn't really lost, so what runs on it is valid.
        let let_go = unsafe {
            surface.configure(&device, &config).unwrap();
            super::present_frame(&device, &queue, &surface, &fence, 1);
            surface.unconfigure(&device);
            let live = destructions();
            assert_eq!(live.len(), 1, "{live:#?}");
            assert_eq!(live[0].thread, thread::current().id(), "a live device's");

            // A question that fails some other way leaves it open whether the device is alive.
            surface.configure(&device, &config).unwrap();
            call_log::fail_next_submit(vk::Result::ERROR_OUT_OF_DEVICE_MEMORY);
            surface.unconfigure(&device);
            let doubted = destructions();
            assert_eq!(doubted.len(), 1, "{doubted:#?}");
            assert_eq!(doubted[0].thread, thread::current().id(), "one in doubt");
            surface.configure(&device, &config).unwrap();
            surface.unconfigure(&device);
            assert_eq!(destructions().len(), 1, "the device goes on being used");

            surface.configure(&device, &config).unwrap();
            super::present_frame(&device, &queue, &surface, &fence, 2);
            let let_go = call_log::hold_next_swapchain_destruction();
            if by_fence_status {
                call_log::fail_next_fence_status(Some(vk::Result::ERROR_DEVICE_LOST));
            } else {
                call_log::fail_next_submit(vk::Result::ERROR_DEVICE_LOST);
            }
            surface.unconfigure(&device);
            assert!(!call_log::fail_next_fence_status(None), "nobody asked");
            let refused = surface.configure(&device, &config);
            assert!(
                matches!(
                    refused,
                    Err(crate::SurfaceError::Device(crate::DeviceError::Lost))
                ),
                "{refused:?}"
            );
            device.destroy_fence(fence);
            let_go
        };
        drop((surface, queue, device, exposed, instance));

        let mut lost = Vec::new();
        let mut wait_for = |count: usize| {
            for _ in 0..1000 {
                lost.extend(destructions());
                if lost.len() >= count {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
            assert_eq!(lost.len(), count, "{lost:#?}");
            lost.last().unwrap().clone()
        };
        let swapchain = wait_for(1);
        assert_eq!(swapchain.kind, Kind::DestroySwapchain);
        assert_ne!(swapchain.thread, thread::current().id(), "a lost device's");
        drop(let_go);
        let device = wait_for(2);
        assert_eq!(device.kind, Kind::DestroyDevice);
        assert_eq!(device.thread, swapchain.thread);
    }
    call_log::destroy_lost_swapchains_apart(false);
}
