# Branch `trunk-oxivideo-fixes`

This branch is the owner's wgpu base: upstream `trunk`, plus the fixes the owner's products need
that `trunk` lacks. This file is not meant for upstream; every other commit is, one PR per fix or per
group named below.

It replaces the vendored copy at `face-masks-rs/vendor/wgpu` (v30.0.1 plus local changes),
whose `VENDORED.md` §1 (lazy adapter selection, gfx-rs/wgpu#10011), §2, §3, §5 and §6 the commits
below port, with §4's tests where wgpu keeps such tests.

## Base

| | Commit | |
|---|---|---|
| Base | `60cef2be8` | upstream `trunk`, 2026-11-25 07:50 UTC, "Implement DXGI Swapchain on Vulkan (#8388)" |

gfx-rs/wgpu#10675, which the branch carried as a merge before this base, is in it (`64bd5d5ab`).

The table gives each commit as it is on this base. A SHA in the text that is not on this branch is a
commit of the branch before its rebase onto `60cef2be8` (whose last commit was `525473bb1`): what the
text says ran there ran on that commit.

## Carried commits

Every commit type-checks on its own (`cargo check`, each crate with its default features; `deno_webgpu` and `cts_runner`
left out, as CI builds them apart): on Linux the workspace with every target, wgpu-hal with the test hooks it has, CI's
two wasm32 rows and the Android libraries; on Windows the workspace, wgpu-hal with the test hooks it has, and the macOS
and iOS libraries; and from Linux the macOS, iOS and Windows libraries, type-checked. The CPU and GPU suites ran at the
tip. Each fix has a test that fails without it and passes with it, except where the table says otherwise. Each fix
commit has a `CHANGELOG.md` entry in `trunk`'s format, without a PR link where it has no PR yet: add the link when one
is opened. Commit 35's two entries link gfx-rs/wgpu#10011, which upstream closed unmerged. 39 refines 35's change, which
no release has, so it has no entry of its own.

| # | Commit | Subject | Fixes | Drop when |
|---|---|---|---|---|
| 1 | `196455d86` | fix(core)!: report a lost device from `poll` as `PollError::DeviceLost` | `VENDORED.md` §6: a poll that finds the device lost panicked in `wgpu::Device::poll`. Adds `PollError::DeviceLost`, a breaking change: `PollError` is exhaustive. | a release contains it |
| 2 | `2f2214ecc` | fix(core): set the bind groups after a group that becomes unused again | Found in review: a pipeline change that left a group without a layout did not set the later groups again, so GL and DX12 used another group's resources, and Vulkan's later sets were incompatible. GPU test, failing on every adapter without it. | a release contains it |
| 3 | `e7acf80a5` | fix(gles): number a pipeline layout's bindings per pass kind | §5: a layout within the per-stage limits that holds more than 16 textures or samplers in all its stages panicked in `set_bind_group`. Render and compute passes number their bindings apart, and a binding that no stage of a pass can see takes no slot. Caps the per-stage buffer and storage texture limits at 128. | a release contains it |
| 6 | `3f7575dc4` | fix(wgpu): unmap a destroyed device's buffers with their set unlocked | Found in review: `Device::destroy` deadlocked on its own lock when another thread dropped a buffer meanwhile. | a release contains it |
| 7 | `7461536bd` | fix(vulkan): give a discarded surface texture's image back | New: Vulkan's discard did nothing (gfx-rs/wgpu#5723, no open PR). The swapchain keeps the discarded texture, with its semaphores, and the next acquisition returns it, as suboptimal as it was acquired, once the submissions that used it have finished. Tested only by commit 26's `discarded_images`, which needs a window. | a release contains it |
| 8 | `f9501dd2b` | fix(noop): report the device type that `NoopBackendOptions` asks for | New: the option was ignored. `None` keeps `DeviceType::Cpu`, and the documentation now says so (it said `Other`). | a release contains it |
| 9 | `a4f14127a` | feat(noop): add surfaces that keep a swapchain's books | Test infrastructure: noop surfaces that configure, acquire, present and discard. An enabled noop adapter now satisfies `compatible_surface`. Changes noop's `Api` types. | upstream takes it, or the tests below are dropped |
| 10 | `a461be088` | feat(noop): check the HAL's surface requirements on noop surfaces | Test infrastructure: records each broken requirement of `wgpu_hal::Surface` and `Queue` as a `SurfaceViolation`. | as commit 9 |
| 11 | `a1d8ed35d` | feat(noop): add test hooks to noop surfaces, devices and queues | Test infrastructure behind wgpu-hal's non-default `noop_test_hooks` feature, which `tests/Cargo.toml` enables. | as commit 9 |
| 12 | `83716d727` | fix(core): report a GPU wait that times out while configuring a surface | GL's bounded waits made configure, unconfigure and drop panic. Configure returns `GpuWaitTimeout` and keeps its configuration; the acquired texture is given back to the HAL before the wait. | a release contains it |
| 13 | `9d55ffa34` | fix: drop replaced handlers and devices with no lock held | Found in review: replacing the uncaptured error handler or the device lost callback, or configuring a surface for another device, dropped the application's state under a lock. | a release contains it |
| 14 | `64b080deb` | fix(core)!: call the application's callbacks only when no lock is held | First review item 4 and VENDORED §2's callback work, as one mechanism: callbacks are queued on the instance and delivered when the outermost `CallbackScope` on the thread closes. The uncaptured error handler runs outside the scopes. `Device::get_queue` is no longer public; `Device::queue` gives a caller the queue as a reference of its own, for gfx-rs/wgpu#10895's `wgpu::Device::queue` (`688afecd0`, in the base). | a release contains it |
| 15 | `bb019f1d6` | fix(core): release a failed submission's locks before its work drops | First review item 2: a failed submission dropped its unsubmitted work under `pending_writes` or `trackers`, and `pre_submit`'s error path released its guards out of order. | a release contains it |
| 16 | `d17a70593` | fix(core): deliver callbacks after errors and in order | Completes commit 14: every error report delivers, nested deliveries keep the order, and an empty queue takes no lock. Its test of concurrent deliveries is built only with `send_sync`, where callbacks are `Send`, as CI's wasm32 clippy row needs (the owner's decision 4 of review 4). | with commit 14 |
| 17 | `368fe398f` | fix(core): check a presented texture's init state under pending writes | Found in review: a presentation could clear a texture that another thread wrote meanwhile. | a release contains it |
| 18 | `897734a3d` | fix(core): destroy the views of surface textures before (un)configuring | §2: views of surface textures the application still holds (gfx-rs/wgpu#4105). A release while unwinding never waits for the snatch lock. Documents that an `as_hal` guard must not be held across surface calls. | a release contains it |
| 19 | `28424982f` | fix(wgpu): log the error of a surface texture released while unwinding | The release reported its error to the default handler, which panicked while unwinding, so the process aborted. | a release contains it |
| 20 | `343d45a57` | fix(core): acquire surface textures under the presentation lock | §2: acquire under the lock, `AlreadyAcquired` checked before the HAL acquire, clear-view failure gives the texture back. | a release contains it |
| 21 | `60b8bd79b` | fix(core): submit a write to a surface texture at once | First review item 3: a write to a surface texture is submitted before `write_texture` returns, so no destruction comes between. Each such write costs a submission. | a release contains it |
| 22 | `bf232fbc4` | fix(core)!: keep a surface texture acquired until the HAL presents it | §2: present holds the surface's lock up to the HAL present; a failed preparation gives the texture back. New HAL contract: configure and unconfigure are synchronized with acquire, discard and present. | a release contains it |
| 23 | `6dc400fc4` | fix(core): return a surface texture's image on every path that ends it | Found in review: `Texture::destroy` of an acquired surface texture, and a release while unwinding, left its image acquired. | a release contains it |
| 24 | `c76dd3fe4` | fix(metal): honour the timeout of a surface texture acquisition | `nextDrawable` waited indefinitely although wgpu-core asks for one second. Type-checked for `aarch64-apple-ios` only, not run. | a release contains it |
| 25 | `9cbe18d19` | docs: document the synchronization that surface configuration relies on | The documentation that goes with gfx-rs/wgpu#10675, which is in the base (`64bd5d5ab`) without it, and corrections of `wgpu::Surface`'s. For upstream (the owner's ruling, 2026-11-27), its #10675 half (wgpu-hal's `Surface::configure`/`unconfigure` and `Queue::submit` contracts, and DX12's and Vulkan's comments) is a docs follow-up to #10675, and its `wgpu::Surface` corrections, which describe `trunk`'s own behaviour, a docs PR of their own: both cut on `trunk`, since here their hunks sit on text of 12, 18 and 22. | a release contains it |
| 26 | `020a5a2e7` | test: add window tests of surface operations on real backends | Window-only cases on real backends. Built, not run. | with commits 7, 18 to 23 |
| 27 | `b7631b639` | test: name the adapter, phase and round in the window tests' failures | Third review item 5: every window trial prints its adapters and fails if it ran on none, `WGPU_SURFACE_TEST_ADAPTER` limits the trials to some adapters, a lost device counts as an error, and a failure names the adapter, phase and round, with the errors and validation messages collected so far. Test file only. | with commit 26 |
| 28 | `89301b661` | fix(core)!: wait for submissions before the queue's idle waits | First review item 1, third review items 2 and 3: dropping the queue and tearing a surface configuration down wait on the fence for wgpu's submissions with no lock held, then check under `command_indices` (`lock_after_submissions`: three tries, then the last wait under the lock). In `Queue::drop`, a wait that finds the device lost skips the idle wait, and any other error aborts (panics without `std`), as gfx-rs/wgpu#9427 made the idle wait's errors do: the GPU may still use what the drop frees. This goes one step past #9427, which has no fence wait: a fence wait's other error aborts too, since the idle wait that would follow requires every submission complete (`Queue::wait_for_idle`'s safety section), and losing the device instead would let `maintain` free what the GPU may still use. A failed wait before a surface teardown loses the device. Breaking HAL contract: `Queue::wait_for_idle` and the teardown in `Surface::configure`/`unconfigure` require every submission complete, or a wait without timeout that gave up (GL, WebGL). | a release contains it |
| 29 | `86eaa6490` | fix(vulkan): wait for the presenting queue in swapchain teardown | First review item 1, third review item 1: `vkQueueWaitIdle` on the swapchain's own queue, which covers its presents (Vulkan 1.4.324), instead of `vkDeviceWaitIdle`, which needs every queue of the device externally synchronized. The DXGI swapchain of the Vulkan backend (gfx-rs/wgpu#8388, the base) waited for the device too: it now waits for the device's queue, under the queue lock from 30 on. The window gate ran (2026-11-12/13; Tests not run here) and added no failure; resizes through this wait, the fallback from 33 on, are slow on AMD's integrated GPUs (Residual behaviour). | a release contains it |
| 30 | `14d7f8341` | feat(vulkan): expose the lock wgpu-hal takes around queue commands | First review item 1: wgpu-hal takes a `QueueLock` around exactly its queue commands and hands it out (`Queue::queue_lock`, `lock_queue`, also on `Device`), for code that submits to wgpu's `VkQueue`. Its own lock is a binary semaphore over `wgpu_sync`'s mutex and condition variable, with no lock_api guard state (third review item 8). | upstream carries an equivalent |
| 31 | `e54845d6d` | feat(vulkan)!: support queues created internally synchronized | Third review items 6 and 7: `device_from_raw` takes a `DeviceQueue` (`#[non_exhaustive]`, `new` and setters; breaking). A queue created with `VK_DEVICE_QUEUE_CREATE_INTERNALLY_SYNCHRONIZED_BIT_KHR` is retrieved with `vkGetDeviceQueue2` and takes no lock; the extension, `vkGetDeviceQueue2` and a non-null queue are checked. Nothing opts in automatically. | upstream carries an equivalent |
| 32 | `db3ad5edd` | feat(vulkan): take the application's queue lock, with scopes and checks | Fork-only extensions (third review items 4 and 6): `QueueLockScope`, an application lock given in `DeviceQueue::lock` and always taken, debug tracking by the lock's identity, the staging methods' asserts, and wgpu-core's `ranked.rs` check that no queue lock is held when it takes a lock (lock validation). | the consumers need neither scopes nor injection, or upstream takes them |
| 33 | `dd1c1f04c` | feat(vulkan): wait on present fences in swapchain teardown | Owner's decision 1 of the third fix round: presents signal fences with `swapchain_maintenance1` (KHR, else EXT, per device), and the teardown waits on them without the queue lock; `vkQueueWaitIdle` under the lock stays the fallback. `Instance::desired_extensions` adds the surface maintenance extensions. | upstream carries an equivalent |
| 34 | `4b9535e7c` | docs: add FORK.md | This file | the branch is dropped |
| 35 | `213af2e5f` | feat(core,dx12)!: select adapters lazily in `request_adapter` | `VENDORED.md` §1, gfx-rs/wgpu#10011: `request_adapter` exposed every adapter to rank them, and DX12 creates a device for each, seconds per adapter (OxQuick measured 2.7 s per start for a Radeon iGPU that then lost the selection). A backend may now select its adapter without exposing the others. DX12 orders DXGI's adapters and exposes them in that order until one exposes, so it creates devices only up to its selection: a probe of OxQuick's DX12 start here went from 2.2 s to 0.26 s. Ported onto `trunk`'s `request_adapters` with one filter and one ranking. The DX12 device test fails at the base. | gfx-rs/wgpu#10775 is released and filters the enumeration that `request_adapter` uses: then only the DX12 selection and its HAL hook go, and OxQuick selects by LUID ("The future of lazy adapter selection", below) |
| 36 | `f0b09937f` | test(noop): select the noop adapter lazily and count adapter queries | Test infrastructure for 35: instance hooks behind `noop_test_hooks`, with which wgpu-core's lazy selection is tested without a GPU, also for a request with a surface. Each of its seven `lazy_adapter` tests fails with one of four mutations of 35; its four HAL tests check the hooks themselves, among them that a fallback request selects no hardware adapter. Upstream, it needs commits 9 and 11. | with 35's DX12 selection |
| 37 | `ad19f2c56` | test: request adapters in a browser whose WebGPU has no adapter | §4's `web_request_adapter`, as wasm gpu tests: `trunk`'s WebGPU backend when `requestAdapter` gives no adapter, and the WebGL fallback of `new_instance_with_webgpu_detection`. They test code that the series does not change; each test that replaces `requestAdapter` fails if the replacement is not installed. The wasm test build now compiles the WebGPU backend. | upstream tests these paths, or the tests are dropped |
| 38 | `c1b055cb7` | perf(core): stop asking backends once no later adapter can win | Review 4 item 4 (the owner's decision 2): with several backends, `request_adapter` asked every backend, so DX12 created a device for its selection, and GL its contexts, after an earlier backend had an adapter that none of theirs could rank before (DX12's device: 0.15 s for the RTX 5090 here, 2 s for the iGPU). It now stops asking there, for `request_adapter` only; the adapter returned and the error stay the same. Tested over 31,944 requests to three test backends: the test fails without the stop, and with a stop on any adapter or in `request_adapters` too. | a release contains it |
| 39 | `e785dec73` | fix(core): ask no backend without the surface to select an adapter | Review 4 item 5 (the owner's decision 5): a request for a surface that has no surface for a backend still asked that backend to select, for a selection that could only be dropped. Such a backend is now enumerated without being asked, and wgpu-hal documents that `surface_hint` is `None` only for a request without a surface, and where an override may ignore it. Two noop hooks: the tests fail without the guard, and with a lazy step that passes no hint or does not check the selection against the surface. `selects_in_dxgi_order` tests DX12's surface path on a DirectComposition surface handle. | with 35's DX12 selection |
| 41 | `2a6075f85` | docs: FORK.md: describe lazy adapter selection | This file | the branch is dropped |
| 42 | `f48473164` | fix(vulkan): enable VK_KHR_zero_initialize_workgroup_memory when used | Found for the consumers' decision 11: on a device older than Vulkan 1.3 that lists the extension, the adapter offered its feature and Naga initialized workgroup memory with it, but the device enabled neither extension nor feature (`VUID-RuntimeSpirv-shaderZeroInitializeWorkgroupMemory-06372`). Upstream `trunk` has the same gap. Tested by the extension list of a Vulkan 1.2 device, which fails without it; no device here is older than Vulkan 1.3. | a release contains it |
| 43 | `f7b5efd5f` | feat(vulkan)!: derive a raw device's capabilities from its features | The consumers' decision 11, the owner's ruling "Pass the enabled features" (2026-11-15): `device_from_raw` used every feature the adapter offers. It takes the device's `enabled_features` (breaking), which `PhysicalDeviceFeatures::from_device_create_info` reads from the creator's `VkDeviceCreateInfo`, or `from_enabled` from its `VkPhysicalDeviceFeatures2` chain, a nested `VkPhysicalDeviceFeatures2` and a structure given twice included; the device's private capabilities, present fences and Naga options follow them, robustness2 only where the physical device reports its properties, timeline semaphores only with their functions and without the adapter's workaround that disables them. Its refusal of a device without a core feature behind the adapter's downlevel flags gave way to 51. Device tests fail with the adapter's capabilities and with the adapter's present fences. | upstream carries an equivalent |
| 44 | `e33aa4f27` | docs: FORK.md: describe caller-enabled features | This file | the branch is dropped |
| 45 | `9912c1ad5` | refactor(vulkan): derive features from given extensions and formats | The owner's decision "Validate, mapping-aware" (2026-11-15) needs one derivation for an adapter and for a device: `to_wgpu` takes the extensions through a predicate and the format support as `FormatSupport`, queried once at exposure. No behaviour change: the adapters' offers are the same (Tests not run here). Its query of the two-plane formats on every physical device is invalid on a Vulkan 1.0 device without `VK_KHR_sampler_ycbcr_conversion`: commit 111 fixes it. | 53 is dropped |
| 46 | `006aa9ce1` | fix(vulkan): derive each feature from the members that enable it | Found for that decision: `TEXTURE_INT64_ATOMIC` held wherever its structure was, and seven features followed their extensions or a structure's presence, not the members that wgpu-hal needs (the VUIDs are in the commit); a raw device with `VK_KHR_buffer_device_address` but not `bufferDeviceAddress` allocated with device addresses. The ycbcr structure goes: no wgpu path needs `samplerYcbcrConversion`. Unit tests fail without it. | a release contains it |
| 47 | `4c19bac4f` | fix(vulkan): enable the dynamic indexing that binding arrays need | Found for that decision: storage resource arrays never enabled `shaderStorageImageArrayDynamicIndexing`, and a second call overwrote `shaderStorageBufferArrayDynamicIndexing`. Texture and storage resource arrays need their descriptors' dynamic indexing; buffer arrays enable uniform buffers' where offered, and do not need it, so that no layout that `e7c9c5d98` accepted is refused (the owner's ruling on review 5). Unit tests fail without it. | a release contains it |
| 48 | `c0605611d` | fix(vulkan): enable what extending features need when requested alone | Found for that decision: eight features that extend another enabled nothing of their own; `EXPERIMENTAL_RAY_HIT_VERTEX_RETURN` alone enabled an extension without the one it requires. Unit tests fail without it. | a release contains it |
| 49 | `d0048e091` | fix(vulkan): enable the extensions P010 and cooperative matrices need | Found for that decision: before Vulkan 1.1, P010 lacked `VK_KHR_sampler_ycbcr_conversion`; before 1.2, cooperative matrices lacked `VK_KHR_vulkan_memory_model`. Synthetic devices only: none here is older than 1.3. | a release contains it |
| 50 | `b44218e15` | fix(vulkan): offer sliced 3D compression from its formats' 3D images | Found for that decision, the brief's example: BC sliced 3D was offered with `textureCompressionBC`, which the specification does not tie to 3D images, and requested alone, neither sliced feature enabled what it was derived from. Both follow the 3D images of every format of the family as wgpu creates them, and a device has them with the family's formats, which a request enables (WebGPU's feature dependencies). Unit tests fail without it. | a release contains it |
| 51 | `9d02bc742` | feat(hal,core)!: give each device its own downlevel capabilities | The owner's decision "Per-device downlevel caps" (2026-11-15): `hal::Device::downlevel_capabilities` (breaking), wgpu-core validates each device against its own, and `wgpu::Device::downlevel_capabilities` reports them (`DeviceInterface`, breaking). A Vulkan device without one of the seven core features behind downlevel flags opens without its flag instead of being refused; wgpu-hal's own devices enable `fullDrawIndexUint32` where offered (review 5); a device has no flag its adapter lacks, in wgpu-hal and in wgpu-core. Unit and device tests fail with the adapter's capabilities, device tests with the refusal. | upstream carries an equivalent |
| 52 | `e31856758` | fix(core): refuse cube array views without CUBE_ARRAY_TEXTURES | Found for that decision: wgpu-core validated no view against the flag, so wgpu-hal created a cube array view on a device without `imageCubeArray` (`VUID-VkImageViewCreateInfo-viewType-01004`). Upstream has the same gap for adapters without the flag. Device test fails without it. | a release contains it |
| 53 | `831f23dac` | feat(vulkan)!: refuse features a raw device was not created with | The owner's decision "Validate, mapping-aware": `device_from_raw` refuses a requested feature that the device's extensions and features do not give, naming it (breaking); `Adapter::device_features` gives those. wgpu-hal's own opening is checked before `vkCreateDevice`, an error rather than a panic, and a randomized round-trip search over partial adapters, against the structures that the adapter queries, keeps it passing. Unit and device tests fail without it. | upstream carries an equivalent |
| 54 | `3fb6198e7` | docs: FORK.md: describe per-device downlevel capabilities | This file | the branch is dropped |
| 55 | `0e59be54b` | fix(vulkan): give colour target holes the first target's blend state | Review 5 item 1: without `independentBlend`, every element of `pAttachments` must be identical, unused ones included (`VUID-VkPipelineColorBlendStateCreateInfo-pAttachments-00605`), but a hole had the default state; since 51, every device created with FFmpeg's features reached it. A hole, whose writes are discarded, now takes the first target's state, on every device. Upstream has the same gap for adapters without the feature. Unit and device tests fail without it: the validation layer reports the differing attachments on every GPU. | a release contains it |
| 56 | `a07c5a37d` | feat(hal,core)!: validate a hal device against what it was opened with | Review 5 item 3: wgpu-core took a hal device's features from the `DeviceDescriptor`, which nothing checked, so a device opened without features could be given line polygon mode. `hal::Device::features` (breaking) gives what a device was opened with, on every backend; `create_device_and_queue_from_hal` refuses a descriptor feature outside it, by name (`RequestDeviceError::FeaturesNotOpened`), and validates the rest as `request_device` does, but not against the adapter's features, which a raw device may exceed. Its limits likewise: `hal::Device::limits` (breaking) gives those a device was opened with, and the descriptor's limits are checked against them, not the adapter's, since a device created outside wgpu may have larger ones (cubecl-wgpu asks for `max_storage_buffer_binding_size` `u64::MAX` where the GPU has `shader64BitIndexing`). Validation tests fail without it. | upstream carries an equivalent |
| 57 | `b83c93d11` | fix(vulkan): query promoted extensions' feature structures by version | Review 5 item 9 (E3): an adapter queried the structures of six promoted extensions only where the device listed the extension, while a device's features follow them by version too. A Vulkan 1.3 device with `textureCompressionASTC_HDR` that does not list its extension now offers `TEXTURE_COMPRESSION_ASTC_HDR`, and wgpu-hal's own opening chains it by version. Unit test fails without it. | a release contains it |
| 58 | `17caa1884` | fix(vulkan): leave a device with its caller when device_from_raw fails | Review 5 item 7: `device_from_raw`'s errors left the device in one of three states, and a caller could not tell whether to destroy it. Every step that can fail now comes before the take: on an error, the device was not taken. Its device test checks a refused queue family, and passes without it too: no real device makes the moved steps fail. | a release contains it |
| 59 | `7c6cd54d0` | fix(vulkan): 16- and 64-bit subgroup operations need extended types | Review 5 item 8: Naga lets subgroup arithmetic take 16- and 64-bit operands, which needs `shaderSubgroupExtendedTypes` (`VUID-RuntimeSpirv-None-06275`), never tracked or enabled. A request of a subgroup feature with one of those types enables it, and an adapter with such a type but without it offers no subgroup feature, as Dawn offers no `subgroups` with `shader-f16` without it. Unit test fails without it. | a release contains it |
| 60 | `0418deb4f` | fix(vulkan): subgroups in task and mesh shaders need those stages | Review 5 item 10 (N4): Naga allows subgroup operations in task and mesh shaders with `SUBGROUP` (`VUID-RuntimeSpirv-None-06343`); on a device with mesh shaders, the subgroup features now need those stages. The rule is in the derivation, beside 59's: Naga's capabilities stay aligned with wgpu's features (upstream #8207). Unit test fails without it. | a release contains it |
| 61 | `525e48527` | fix(vulkan): enable the portability subset wherever a device lists it | Review 5 item 10 (E5, N3): the subset's restrictions are the implementation's, whose devices must enable it (`VUID-VkDeviceCreateInfo-pProperties-04451`), and wgpu-hal enabled it only on Apple targets; it now enables it wherever it is listed. `POLYGON_MODE_POINT` there needs `pointPolygons` (`VUID-VkPipelineRasterizationStateCreateInfo-pointPolygons-04458`), which MoltenVK does not have. Unit tests fail without it; no portability implementation here. | a release contains it |
| 62 | `1c398ae95` | fix(vulkan): 64-bit atomic minimum and maximum need only buffer atomics | Review 5 item 10 (N5): `SHADER_INT64_ATOMIC_MIN_MAX`, storage-buffer only, also needed and enabled `shaderSharedInt64Atomics`; only `SHADER_INT64_ATOMIC_ALL_OPS` does now (`VUID-RuntimeSpirv-None-06278`, `-06279`). Unit test fails without it. | a release contains it |
| 63 | `f38194496` | fix(vulkan): enable extension dependencies below Vulkan 1.2 | Review 5 item 10 (N6): ray queries, acceleration structures and the two-plane formats enabled extensions without those they require (`VUID-vkCreateDevice-ppEnabledExtensionNames-01387`), and the features did not need them. Unit test fails without it; synthetic devices only: none here is older than Vulkan 1.3. | a release contains it |
| 64 | `8f66a21c6` | fix(vulkan): gate ray tracing's debug printing on the device's version | Review 5 item 12 (E6): Naga's ray-tracing debug printing declares `SPV_KHR_non_semantic_info`, which needs Vulkan 1.3 or its extension on the device (`VUID-VkShaderModuleCreateInfo-pCode-08742`), but was gated on the loader's version. Unit test of the rule, without a device: none here is older than Vulkan 1.3. | a release contains it |
| 65 | `64e40c398` | fix(vulkan): split indirect mesh task draws without multiDrawIndirect | Review 5 item 12 (H5): `draw_mesh_tasks_indirect` gave several draws to one command without `multiDrawIndirect` (`VUID-vkCmdDrawMeshTasksIndirectEXT-drawCount-02718`, `-02719`), reachable from a device created with mesh shaders but without it. The three indirect draws now split through one function. No test: every device here with mesh shaders has `multiDrawIndirect`. | a release contains it |
| 66 | `2b782c650` | fix(vulkan): don't rely on maintenance5 for depth-stencil swizzles | Review 5 item 12 (H2): a `One` swizzle on a depth-stencil view relied on `depthStencilSwizzleOneSupport`, which `maintenance5` brings and wgpu-hal never enables. Every such swizzle now takes the conversion to `A`, which samples the same. No test: nothing a test can see changes. | a release contains it |
| 67 | `c99125ced` | fix(vulkan): keep the RADV memory budget workaround for raw devices | Review 5 item 12 (H3): a raw RADV device that enabled `VK_EXT_memory_budget`, which wgpu-hal hides there, was queried for budgets; they need the physical device's offer as well now. Unit test fails without it. | a release contains it |
| 68 | `671b57f33` | fix(vulkan): refuse a swapchain the device cannot create or present | Review 5 item 12 (H4): a device created without `VK_KHR_swapchain` panicked in `create_swapchain`, and surface support was asked of queue family 0 (`VUID-vkQueuePresentKHR-pSwapchains-01292`). Both are refused with a `SurfaceError`, asking of the device's own family. Device test fails without it on RADV, the only driver here with `VK_EXT_headless_surface`: the old path called the unloaded swapchain functions and panicked. | a release contains it |
| 69 | `3e2d87d40` | fix(naga,vulkan): declare binding-array indexing capabilities in SPIR-V | Review 5 item 5, the lane's decision 4: Naga's SPIR-V declared no `*ArrayDynamicIndexing` or `*ArrayNonUniformIndexing` capability (`VUID-StandaloneSpirv-*ArrayDynamicIndexing-10127` to `-10130`, `VUID-RuntimeSpirv-*ArrayNonUniformIndexing-10134` to `-10137`), and `arrayLength` of a non-uniform element lacked its `NonUniform` decoration. Naga declares them where it indexes so, and wgpu-hal allows those of the features the device was created with, which 47 enables. Uniform buffer arrays declare theirs only where allowed (Residual behaviour). Two SPIR-V snapshots change. Naga tests fail without it. | a release contains it |
| 70 | `5649a0c8e` | docs: FORK.md: describe the fixes for devices created elsewhere | This file | the branch is dropped |
| 71 | `5c785c504` | fix(core): offer a hal adapter as enumeration offers it | Found by the consumers' lane (fix round 2, item 1): `Instance::create_adapter_from_hal` skipped what enumeration does to an adapter, so a wrapped adapter kept the driver's buffer limit, and a device that requested the adapter's limits panicked in indirect validation on an adapter whose `maxBufferSize` exceeds `u32::MAX`: NVIDIA's Vulkan adapters, as wgpu-interop wraps the devices FFmpeg creates. One step now makes the adapter the instance offers, enumerated or wrapped: its buffer limits fit indirect validation, and strict compliance filters its features and limits. Upstream `trunk` has the same gap (`60cef2be8`). Unit tests fail without it, and the device test on NVIDIA. | a release contains it |
| 72 | `e1cd24c12` | docs: FORK.md: describe the hal adapter fix and the open questions | This file | the branch is dropped |
| 73 | `9eaee6a3f` | feat!: a present-scaling mode on SurfaceConfiguration | The resize lane's R1 (`OXQ-resize-smoothness.md` §6.2 and §7.5.1), landed by the owner's "Land the set" (2026-11-16) and matched to gfx-rs/wgpu#10196's branch (the owner's "Match their branch now", the same day): `SurfaceConfiguration::scaling_mode` and `SurfaceCapabilities::scaling_modes`, `Auto` being the first of `Stretch`, `AspectRatio` and `OneToOne` listed (it still prefers `Stretch`, the owner's earlier ruling) and configured again without a scaling where the backend refuses the mode chosen (`hal::SurfaceError::UnsupportedScalingMode`, breaking). A DXGI window swapchain, DX12's or the Vulkan backend's (gfx-rs/wgpu#8388, the base), offers `Stretch` and `OneToOne` (`DXGI_SCALING_NONE`; on DX12 another scaling replaces the swapchain), a composition swapchain none; a Vulkan swapchain offers what `VkSurfacePresentScalingCapabilitiesKHR` reports for every present mode wgpu configures, through `swapchainMaintenance1`, and refuses an extent outside the scaled range; Metal offers `Stretch` and `AspectRatio` (`contentsGravity`, set only for an explicit mode since 79). `hal::Device::supports_present_scaling` (breaking), for a surface: a device created elsewhere without what the modes need accepts `Auto` only, as a Vulkan device without `swapchainMaintenance1` does for a Vulkan swapchain, while the DXGI swapchain of the Vulkan backend needs nothing of the device. Measured on this machine by the resize lane (DX12 window swapchains: stretched frames 17 % to 0 %). | a release contains #10196's scaling mode |
| 74 | `63c5aef6b` | docs: create_adapter_from_hal: the caller vouches for its adapter | The owner's ruling on 71's open question, "Keep accepting them" (2026-11-16): the documentation says what enumeration would not have offered. | a release contains 71 |
| 75 | `c58612f6d` | docs: FORK.md: describe present scaling and its open questions | This file | the branch is dropped |
| 76 | `ba718b42a` | feat!: the capabilities of a surface for a device | The owner's "Add it now" (2026-11-16): `Surface::get_capabilities_for_device`, the capabilities against which `configure` validates for a device, so that a consumer on a device created elsewhere (wgpu-interop, FFmpeg; OxQuick is one) picks `OneToOne` only where it is valid. `wgpu::custom::SurfaceInterface` requires it (breaking for custom backends; `BREAKING:` in the CHANGELOG since 91, and `!` in the subject). | a release contains #10196's scaling mode and a per-device query |
| 77 | `c3873bbc2` | feat!: a background colour for the uncovered part of a surface | The resize lane's R2, window half (`OXQ-resize-smoothness.md` §7.5.4), sent to this lane by the owner (2026-11-16): `SurfaceConfiguration::background_color` and `SurfaceCapabilities::supports_background_color`. A DXGI window swapchain, DX12's or the Vulkan backend's, takes it with `OneToOne` (`IDXGISwapChain1::SetBackgroundColor`); both present with `Present1`. Other surfaces refuse a colour. The owner kept the field ("Keep the config field", 2026-11-17). The `#808080` probe (the resize lane, `OXQ-resize-smoothness.md` §8.8.5, 2026-11-17) showed the composition taking the components as encoded values, so DXGI gets the sRGB-encoded components, by the owner's criterion, from both DXGI swapchains. The new fields are breaking (`BREAKING:` and a "Major changes" entry since 91, and `!` in the subject). | a release has an equivalent |
| 78 | `026a60c5b` | docs: FORK.md: describe device capabilities and the background colour | This file | the branch is dropped |
| 79 | `fd557406e` | fix(metal)!: leave a layer's contentsGravity alone under Auto | The owner's ruling on Metal's layer, "Touch it only for an explicit mode" (2026-11-17): Metal sets the layer's `contentsGravity` only for an explicit scaling mode, as `raw-window-metal`'s "Semantics" ask of a library that is handed a layer; `Auto` leaves it as it is, also the gravity of an earlier explicit mode. `hal::SurfaceCapabilities::auto_keeps_placement` (breaking): wgpu-core configures `Auto` as it is on such a surface instead of resolving it to a listed mode. Type-checked for iOS and macOS; nothing ran on Apple hardware. | a release contains #10196's scaling mode with the layer left alone under `Auto` |
| 80 | `0b0b1a4f2` | docs: FORK.md: Metal's layer and present scaling's upstream proposal | This file | the branch is dropped |
| 81 | `999355e39` | feat: let callers match on why a device request was refused | The wgpu-move lane's round 4, item 2, the owner's "Fork round now, before landing" (2026-11-17): `RequestDeviceError::as_core` (the wgpu-core error, on its backend) and `wgpu_core::limits::FailedLimit::{name, requested, allowed}`, shaped on upstream's `Device::as_core` (`ef4d18d4b`). Upstream trunk has neither (`110b5881f`). | upstream takes the accessors |
| 82 | `9cc6c7580` | fix(vulkan)!: use Vulkan 1.1's properties2 commands where allowed | The wgpu-move lane's round 4, item 3, the owner's "Fork item: core on 1.1+" (2026-11-17): a physical device takes `vkGetPhysicalDeviceProperties2`, `...Features2`, `...MemoryProperties2` and `...FormatProperties2` from Vulkan 1.1 where the instance and it are both 1.1 or later, else from `VK_KHR_get_physical_device_properties2` where enabled (`vulkan::properties2`). An instance without the extension had crippled adapters, and devices that panicked reading their memory budget. `VK_EXT_memory_budget` is dropped where the commands are missing; `Instance::from_raw`'s contract changes (breaking: `BREAKING:` since 84, which gives `instance_api_version` its one meaning; `!` in the subject). | a release contains an equivalent |
| 83 | `6aee162f3` | docs: FORK.md: describe device-request reasons and core properties2 | This file | the branch is dropped |
| 84 | `ef85870ef` | fix(vulkan)!: cap each device's version and check extension dependencies | Review 6, items 1 and 4, landed together as the owner asked: `instance_api_version` is the instance's `apiVersion`, one meaning, which wgpu-hal's own instance now passes (1.3, or 1.0 on a 1.0 loader) instead of the loader's version; each physical device is capped once, where the adapter inspects it and on the DRM surface's path, at the lower of its version and the instance's (`InstanceShared::effective_device_version`), the specification's "Valid Usage for Newer Core Versions", and every use of core functionality follows it. A device extension is enabled only where its `vk.xml` dependencies hold (`vulkan/dependencies.rs`, written as `vk.xml` writes them and checked against an oracle that parses `vk.xml`'s own strings, names every extension that wgpu-hal asks for, which a debug assertion keeps; a dependency on an extension promoted with nothing made optional, as `VK_KHR_external_semaphore`, is met by the version that promoted it); a device that lists `VK_KHR_portability_subset` but cannot enable it is hidden, and so is a 1.0 driver with a patch number that lacks what 1.0 needs (the old `== API_VERSION_1_0`). `from_raw`'s contract: breaking. Pinned on the CPU (the decision functions) and on every GPU here (instances created for Vulkan 1.0, one under the validation layer). | a release contains an equivalent |
| 85 | `3b326a2b7` | fix(vulkan): refuse a configuration before releasing the swapchain | Review 6, item 2: Vulkan checks the device and the surface (VUID-vkGetPhysicalDeviceSurfaceCapabilities2KHR-pSurfaceInfo-06522), then the scaling mode and the colour, before it releases the configured swapchain, so a refusal keeps it, as DX12, Metal and noop do, and keeps the caller's chain (the owner's "Keep ours"). The DXGI swapchain of the Vulkan backend refuses its scaling mode and colour before it releases its swapchain too. The chain setter's documentation names every refusal that leaves the chain set. Pinned on RADV's headless surface. | 73 lands upstream (it goes into #10196's PR) |
| 86 | `767e6fa62` | perf(vulkan): load the present-scaling query once per surface | Review 6, item 6: `VK_KHR_get_surface_capabilities2`'s functions are loaded with the surface instead of for each query (two `vkGetInstanceProcAddr` lookups a query; review 6 counted ten in one configuration). Pinned on RADV through a counting `vkGetInstanceProcAddr`. | 73 lands upstream |
| 87 | `4840a90e9` | fix(core): bucket an adapter as its backend exposed it, then adjust it | Review 6's out-of-range finding: under strict WebGPU compliance, enumeration and `request_adapter` with limit bucketing offered no adapter, the strict filter having removed what every bucket asks for (upstream `trunk` has the same order). Enumeration now buckets first, as the hal path does, and the bucket records the backend's capabilities. The other order is recorded in the open list. Pinned on noop, the bug shown first by the same tests. | a release contains an equivalent |
| 88 | `f0e01b7ec` | docs: create_adapter_from_hal: bucketing matches enumeration | Review 6, item 5, after 87, written from 87's pin. | a release contains 71 and 87 |
| 89 | `67b8a9784` | docs: unreported resizes, refused scaling modes, request reasons | Review 6, items 7 and 8: `Outdated` may not come on a resize (reconfigure on the window's resize), `as_core`'s full list of reasons, `OneToOne`'s corner under a rotated display, the web backend's lost surface, what a refused mode leaves configured, and how to tell a refused listed mode from an unlisted one. | 73 and 81 land upstream |
| 91 | `fc24ab2b8` | docs: CHANGELOG: mark breaking surface configuration changes | Review 6, item 3: a "Major changes" entry with the migration diff for `scaling_mode` and `background_color`, `BREAKING:` lines for the hal fields and the custom backend's method, and the noop option's "Added" line. | the branch is dropped (each line goes with its commit's PR) |
| 92 | `a15f712ef` | docs: FORK.md: describe the instance, surface and request fixes | This file | the branch is dropped |
| 93 | `1a459d89a` | fix(core): report WebGPU's subgroup sizes under strict compliance | The owner's answer on review 6's open point, "WebGPU's 4 and 128" (2026-11-18): under strict compliance, an adapter without `SUBGROUP` (every adapter, as wgpu keeps the feature native-only) reports `subgroup_min_size` 4 and `subgroup_max_size` 128, as WebGPU's "new adapter info" sets them where "subgroups" is not supported, in the step that every adapter of the instance takes (`adjust_exposed_adapter`): enumerated or given to `create_adapter_from_hal`, bucketed or not. It reported the backend's sizes, or its bucket's. Upstream `trunk` keeps the backend's on enumeration too (`110b5881f`). Pinned on noop. This commit also carries its own row. | a release contains an equivalent |
| 94 | `d847a1ce9` | fix(core): deliver callbacks after a panic that does not unwind | Found by the consumers' lane (round 9, OxQuick's island regression): on `wasm32-unknown-unknown` a panic traps without unwinding, and the page goes on calling into the instance with the thread's panic count raised, which nothing lowers. 14's `PendingCallbacks::deliver` read the count as an unwinding thread, so after one red row of a browser suite no later row's `map_async` callback was ever called (OxQuick's `dom_canvas_island_sources`: `renders: 0` on fresh devices). The count is read only under `cfg(panic = "unwind")`, as OxQuick's `oxquick_runtime::unwinding()` reads it. No test in wgpu's suites (Tests not run here). This commit also carries its own row. | with commit 14 |
| 95 | `f372bbd65` | fix(gles): ask EGL for the newest desktop GL; claim what naga writes | The consumers' lane (round 9): OxiVideo main's FX30 takes this fix on its v30 branch (`v30.0.0-oxivideo-fixes`, `2b2b06c08`), ported here. NVIDIA's EGL grants exactly the core version asked for, so the 3.3 request left a GLSL 3.30 context that listed `GL_ARB_compute_shader`, and `request_device` failed with "Parent device is lost" when wgpu built its indirect-validation pipeline. EGL is asked for the newest desktop GL from 4.6 down to 3.3, and the GL adapter claims a shader capability only where naga's GLSL backend writes it at the context's version (`back::glsl::Features::unsupported_at`). Pinned by naga's `glsl_features` and wgpu-hal's GL adapter unit tests, and on eddy2lnx's NVIDIA (Tests not run here). For upstream (the owner's ruling, 2026-11-27): gfx-rs/wgpu#11062 (open) makes the EGL step-down, 4.6 down to 3.3, and also presents with configs that are not native-renderable on X11 and Wayland, which this commit lacks. Support it, and file only the rest on top of it: naga's `back::glsl::Features::unsupported_at` with `glsl_features`, the GL adapter's capability claims with their unit tests, EGL's `asks_for_desktop_gl` (no versioned desktop request on EGL 1.4 without `EGL_KHR_create_context`), and the GLES-minor warning only where a desktop context is granted. This commit also carries its own row. | a release contains an equivalent |
| 96 | `52782c019` | fix(vulkan): never record a texture barrier with an empty stage mask | Found by wgpu-interop's phase 2 verification: wgpu-interop wraps images that another API or queue wrote with `create_texture_from_hal(.., TextureUses::empty(), ..)` (`GENERAL`, the contents kept), and the first barrier out of that state had `srcStageMask` 0, which needs `synchronization2` (`VUID-vkCmdPipelineBarrier-srcStageMask-03937`; a transition into no usage gave `dstStageMask` 0, `-dstStageMask-03937`). The validation layer reported it in four of wgpu-interop's suites, on Windows and on eddy2lnx's NVIDIA and AMD. `transition_textures` starts its masks at `TOP_OF_PIPE` and `BOTTOM_OF_PIPE`, as `transition_buffers` and the acceleration-structure barrier do: they name no stage in those scopes, which is what an empty mask means where `synchronization2` is enabled, so nothing waits differently. Upstream `trunk` has the same gap (`1edb79d1b`). GPU test fails without it on Vulkan under the validation layer. This commit also carries its own row. | a release contains it |
| 97 | `32d663084` | fix(dx12): name only a plane-slice texture's own plane in its barriers | Found by wgpu-interop's phase 2 (its D3D12 plane imports): `push_barrier` ignored `Texture::plane_slice_override` (`with_plane_slice`, gfx-rs/wgpu#9551, in v30). For a wrapper's whole range it recorded one barrier over `D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES`, so it also transitioned the other planes, whose states the other wrappers track; for a part of it, it named plane 0's subresources, so a chroma wrapper transitioned luma. D3D12 keeps a state per subresource, and the before-state of each transition must agree with it ("Using Resource Barriers to Synchronize Resource States"), which the debug layer checks; copies kept working because a texture in `COMMON` is promoted to `COPY_DEST` and `COPY_SOURCE` without a barrier. A barrier's subresources now come from one function (`Subresources::transitioned_by`), and a plane-slice texture's name its own plane over its range. Unit tests fail without it (a whole plane-1 wrapper got every subresource, a part of one plane 0's). The DX12 GPU test writes and reads each plane of a two-layer NV12 resource through its wrapper, a layer at a time; it sees mismatched states only under the D3D12 debug layer, which no machine here has (Tests not run here). Upstream `trunk` has the same gap (`183f1a5ac`). This commit also carries its own row. | a release contains it |
| 98 | `5f2fb8d83` | fix(dx12): allow multi-planar storage where the device supports it | gfx-rs/wgpu#10910 (`127881124`, in this branch's base) removes the storage capabilities of every multi-planar format in wgpu-core: it supersedes this row's earlier refusal of storage where the format's own features lack it, but also loses storage that works on DX12 (a UAV per plane; D3D12 reports typed UAV support for NV12 and P010 on devices that have it). The backends decide instead: Vulkan and Metal already report no storage for multi-planar formats, GLES and noop nothing, and DX12 keeps what `CheckFeatureSupport` reports for the format, limited to what both plane formats support. P010 keeps no storage on Intel, whose UAV of a P010 chroma plane takes the luma plane's extent (an Arc B570, driver 32.0.101.9175). GPU tests store into each plane of NV12 and P010 textures through storage views, check each view's extent and read the planes back, or check that creating the texture fails where the adapter reports no storage. These GPU tests follow what the adapter reports, so without this commit they check the refusal and pass; where DX12 reports storage they pin the stores, each plane view's extent and Intel's P010 exclusion. Commit 107's test checks the report against D3D12's own and fails without this commit. Not filed upstream. | upstream takes it |
| 99 | `c113cd32e` | fix(vulkan): make descriptor pools on first use, none for empty layouts | Found by wgpu-interop's verification on eddyold (v2-old): AMD's Windows driver for the 9950X's Radeon iGPU (32.0.21042.62) aborted the process inside `vkCreateDescriptorPool` (`FAST_FAIL_FATAL_APP_EXIT` in amdvlk64.dll) in about 1 of 5 to 10 runs of wgpu-interop's `--lib` tests in fork mode; stock wgpu 30 never did; its allocator (gfx-rs/wgpu#9161) also makes the pool up front, but with no pool size for an empty layout (the `{SAMPLER, 1}` size came with #10124). The pool was the one `register_layout` made up front for an empty layout (`FREE_DESCRIPTOR_SET`, 64 sets, one `{SAMPLER, 1}` size, for #10124's `poolSizeCount` rule), from wgpu-core's `Device::new` and from the tests' layouts. A plain ash program making the same pool did not crash and the validation layer is clean, so the driver's fault is not understood: the fix takes the call away. A layout's pools are now made by its first bind group, and a layout without descriptors makes none: its groups get no set, which `set_bind_group` does not bind (no shader can use one) and does not name. Upstream `trunk` has the same allocator and up-front pool (`60cef2be8`; the allocator came with #9161, in v30.0.0). Tests: two unit tests count the pool and set calls through a device that has no other function (an empty layout makes none, one with descriptors none until its first set; the first fails without the fix), and `EMPTY_BIND_GROUPS_BESIDE_A_USED_ONE` (GPU) sets empty groups below and above a used one, before and after it. On eddyold's Radeon, wgpu-interop's `--lib` tests in fork mode (`WGPU_ADAPTER_NAME=radeon`) ran 20 times, and its Vulkan tests alone 40 times, without an abort or a new crash dump. The abort did not reproduce at the parent that day either (10 and 40 runs, against v2-old's 2 in 10), so those runs show no regression; that the call is gone rests on the unit tests. This commit also carries its own row. | a release contains it |
| 100 | `45cb3dff6` | fix(vulkan): add a fence pool's fence only after its submission returns | Found by wgpu-interop's verification on the Adreno 650 (v2-and), which has no timeline semaphores: `Queue::submit` pushed the fence it signals to `FencePool::active` and released the pool's lock before `vkQueueSubmit`, so a `get_fence_value` on another thread called `vkGetFenceStatus` on it during the submission, which needs the fence externally synchronized (UNASSIGNED-Threading-MultipleThreads-Read; 30.0.2 has the same code). v2-and's patch, reviewed: the fence goes into `active` once `vkQueueSubmit` has returned, and back to `free` if it failed; a wait for that value reports the device lost (commit 105). Until then it is in neither list, so polls count its value as pending and `maintain` cannot reset it; `wait` asks only for values whose submission returned (wgpu-core waits up to `last_successful_submission_index`, which it advances after `submit`). Submissions are externally synchronized, so `active` stays ascending. Upstream fixed the race differently in gfx-rs/wgpu#10960 (`8ca8e0ce7`, in this branch's base): it holds the pool's write lock across `vkQueueSubmit` (here, across the wait for the queue lock too, so every poll waits on a producer that holds it), and leaves a failed submission's fence in `active`; the rebase onto the base kept this commit's side of `submit`. Test: `a_fence_pool_polled_while_another_thread_submits` (device test, a device without timeline semaphores on every adapter) submits 1000 times while another thread polls; under the validation layer on the RTX 5090 it reported 20 threading errors in each of five runs before gfx-rs/wgpu#10960 and this commit, and none with this commit. That test passes without this commit too, as #10960 closes the same race; commit 106's test fails with #10960's lock across the submission. On the Adreno 650 under layer 1.4.363.1, wgpu-interop's `deferred_wgpu_waits_under_concurrent_polls`, `wgpu_waits_under_concurrent_polls` and `readback_terminals` (fork mode) reported 20, 22 and 8 threading errors before #10960 and this commit and none with this commit in three runs, its 13 tests passing each time. This commit also carries its own row. | upstream takes this commit's side of `submit`, which holds no lock across the driver call |
| 101 | `010cdf22b` | fix(vulkan): reset a command pool before destroying its framebuffers | Found by wgpu-interop's Android verification (fin-and) on the Adreno 650, driver build 09/11/20: `vkResetCommandPool` reads a framebuffer that `vkDestroyFramebuffer` has freed (at +0x20c of the object), and `CommandEncoder::reset_all` destroyed the encoder's cached framebuffers before resetting its pool. That order is valid: the command buffers are not pending (VUID-vkDestroyFramebuffer-framebuffer-00892, VUID-vkResetCommandPool-commandPool-00040). Under GWP-ASan a wgpu-only repro crashed, and fin-and's C repro with guard-page allocation callbacks faults in that order (5 of 5) and never with the reset first (4 of 4). `reset_all` now resets the pool first. It is the only place wgpu-hal destroys an object that the pool's recorded command buffers used before resetting the pool: `CommandEncoder`'s `Drop` destroys the pool before its framebuffers and views, and wgpu-core resets an in-flight encoder before it releases the resources its trackers hold (`EncoderInFlight`'s field order). Upstream `trunk` has the same order (`0c36da8c5`). Unit test: the pool and framebuffer calls, in order, through a device that has only those functions; it fails with the old order. wgpu-hal's unit tests pass here; on the M4, wgpu-gpu on MoltenVK fails 6 tests with the fix and the same 6 and a flaky timestamp test without it. On the RTX 5090, wgpu-hal's Vulkan device tests pass, and wgpu-gpu's bind group and render tests pass on every adapter but for one of the five Vulkan zero_init depth-stencil tests that fail at the parent. On the Adreno 650, fin-and's C repro faults in wgpu-hal's old order 5 of 5 times and never with the reset first (5 of 5); fin-and's wgpu-only repro, under a layer that gives every framebuffer guard-page allocation callbacks, crashed in `vkResetCommandPool` 5 of 5 times at the parent and passed 5 of 5 times with the fix. Without the layer both passed 100 runs; GWP-ASan, which samples few processes, caught none (fin-and's loop caught 1 in 136). This commit also carries its own row. | a release contains it |
| 103 | `106716ba4` | test(vulkan): read back the DXGI swapchain's scaling and colour | Review 7, item 7: the scaling trial's DXGI-on-Vulkan leg read back nothing. `vulkan::Surface::raw_dxgi_swapchain` (new, as `raw_native_swapchain`) gives the trial the swapchain: on a window's surface `Auto`, `Stretch` and `OneToOne` each give it their `DXGI_SCALING` (`GetDesc1`) and the colour DXGI applies (`GetBackgroundColor`); through wgpu-hal `AspectRatio` is refused and the configured swapchain is kept, identified by a private-data mark set before the refusal (the review asked for a present after the refusal; the mark shows the same swapchain object kept, which a present would not); a composition surface lists no mode and no colour, wgpu-hal refuses each mode, and `Auto` presents. Passes on the RTX 5090; REDs: the scaling always `STRETCH`, the colour never set, the refusal after the release: each fails. | upstream takes it |
| 104 | `2c0a996f9` | fix(vulkan): refuse DXGI swapchains on devices without interop | Review 7, item 6: a device from `device_from_raw` keeps only what it was created with (commit 43), so it can lack timeline semaphores, `VK_KHR_external_memory_win32` or `VK_KHR_external_semaphore_win32`, which the DXGI swapchain's interop needs and the instance checks only per adapter; configuring a surface released the configured swapchain and then failed, or broke VUID-VkSemaphoreTypeCreateInfo-timelineSemaphore-03252. `create_swapchain` refuses such a device with `SurfaceError::Other`, naming what it lacks, before the release; `device_from_raw`'s doc names the requirement. The trial refuses all three on the RTX 5090; RED: the refusal taken out, the validation layer reports 03252. | upstream takes it |
| 105 | `394f320e9` | fix(vulkan): report a lost device to waits on failed submissions | Review 7, item 8: with commit 100 a failed submission's fence goes back to `free`, so a later `wait` for its value found no fence and panicked as a usage error (wgpu-core only in a narrow race; a wgpu-hal user by acquire, failed submit, discard, acquire). The pool records the highest failed value (`FencePool::failed_up_to`, by a guard in `Queue::submit` that covers every error return after the surface textures took the value), and `wait` reports `DeviceError::Lost` for it; a value never submitted still panics. No lock is held across `vkQueueSubmit` (ruling r2). `call_log::fail_next_submit` is the test's `vkQueueSubmit` result hook. Test: `a_wait_for_a_failed_submissions_value_reports_the_device_lost`, passing on the RTX 5090; RED: without the `Lost` arm the wait panics. | with commit 100 |
| 106 | `33884d4e7` | test(vulkan): poll a fence pool while a submission waits to submit | Review 7, item 5: commit 100 had no test that fails without it on this base. `a_fence_pool_is_polled_while_a_submission_waits_for_the_queue_lock` holds the queue lock, keeps a submission waiting for it and polls the fence, which must answer within 10 s, at 0. Passes on the RTX 5090; RED: the pool's write lock held across the queue lock (gfx-rs/wgpu#10960's shape), the poll answers only after the submission, at 1. | with commit 100 |
| 107 | `b0c43fbf5` | test(dx12): check multi-planar storage against D3D12's UAV support | Review 7, item 5: commit 98 had no test that fails without it on this base. `DX12_PLANAR_STORAGE_FOLLOWS_D3D12` checks NV12's and P010's `STORAGE_BINDING` against D3D12's own UAV support for the format and both plane formats (`CheckFeatureSupport`), P010 on Intel excepted. Passes on the RTX 5090 and WARP. With gfx-rs/wgpu#10910's removal of the planar formats' storage restored, it fails on both, at NV12. | with commit 98 |
| 108 | `930c7015c` | refactor(vulkan): drop the dependency table's dead entries | Review 7, item 13: commit 84's table listed `VK_EXT_sampler_filter_minmax` and `VK_KHR_sampler_mirror_clamp_to_edge`, never enabled (their pushes are comments), and the reorder entry out of order, which left `VK_KHR_sampler_ycbcr_conversion`'s comment above another entry. Both entries go, from `VK_XML_DEPENDS` and `EVERY_EXTENSION` too, and the reorder entry moves among the EXT ones. `every_enabled_extension_has_its_dependencies` now fails on a table entry that no device or request enables; RED: `VK_EXT_sampler_filter_minmax` back, the test names it. | with commit 84 |
| 109 | `72346526c` | test(vulkan): read back the reorder features and raw workarounds | Review 7, item 13: no test read the invocation-reorder structure back through `from_enabled` (commit 53), and commit 43's pin tested the capability derivation alone, so it stayed green if `device_from_raw` passed empty workarounds. The reading test chains the reorder structure (RED: `from_enabled` without it, that test alone fails); `offers_everything` offers it, as its doc says; `a_raw_device_takes_its_adapters_timeline_semaphore_workaround` creates a raw device with the adapter's `DISABLE_TIMELINE_SEMAPHORES` set and unset (RED: no workarounds passed, it fails with the workaround set). Passes on the RTX 5090. | with commits 43 and 53 |
| 110 | `426fcf8eb` | refactor(vulkan): assert the device that releases a DXGI swapchain | Review 7, item 13 (verifier 2's F3) and item 9's nit: the DXGI teardown asserts, in debug builds, that the releasing device is the swapchain's own, as the Vulkan swapchain's does, and its comment says the device's queue is idle (commit 29 waits for that queue, not the device). No test: the assertion fires only on a caller that breaks `Surface::unconfigure`'s contract, and the comment changes nothing. | with commit 29 |
| 111 | (this commit) | fix(vulkan): query two-plane formats only on devices that have them | Found checking 45 for the fork's inventory (2026-11-27): 45's `FormatSupport::query` asked every physical device about `G8_B8R8_2PLANE_420_UNORM` and `G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16`, which `trunk` asked about only behind the ycbcr structure. A command on a physical device may name an enumerant only of a core version or a device extension that the device supports ("Valid Usage for Enumerated Types", `VUID-vkGetPhysicalDeviceFormatProperties-format-parameter`), and those formats are Vulkan 1.1's and `VK_KHR_sampler_ycbcr_conversion`'s. The query now asks only a device with one or the other, at its effective version. No offer changes: `to_wgpu` already required one of them for `TEXTURE_FORMAT_NV12` and `TEXTURE_FORMAT_P010`. Unit test `a_physical_device_is_asked_only_about_the_formats_it_has`, through an instance whose one command is a `vkGetPhysicalDeviceFormatProperties` that records what it is asked; RED: the gate taken out, it fails. It passes on this PC with wgpu-hal's CPU tests (143) and its Vulkan device tests (25, on the RTX 5090); no device here is older than Vulkan 1.1. This commit also carries its own row. | with commit 45 |

Natural upstream PRs: 1, 2, 3, 6, 7, 8, 24, 96, 97, 99 and 101 each alone; the noop series 9 to 11; 12 and 13 after it
(their tests use it); the callbacks 14, 15, 16 and 94; 100 after PR B below, whose lock it submits under; the surface
series 17 to 23; 95 on top of gfx-rs/wgpu#11062 (its row); 25 as two docs PRs (its row); 26 and 27 with the PRs whose
fixes they test. The queue-lock stage (third review item 12), after an upstream issue first:

- **PR A:** 28 alone (gfx-rs/wgpu#10675, which it needed, is in the base). Its tests and noop checks need commits 9 to 12 (third review
  item 12).
- **PR C:** 29 alone, with the window results.
- **PR B:** 30, a minimal lock that wgpu-hal exposes: no scopes, no injection, no public tracking, no wgpu-core hook.
  After C, whose test call log it moves and whose idle waits it locks.
- **PR D:** 31, internally synchronized queues, on B.
- **Present fences:** 33, after C and B (it keeps C's wait, under B's lock, as its fallback). Its tests give the device
  an instrumented lock through 32's injection; without 32 they would use B's handed-out lock instead.
- **Fork-only:** 32 stays here. Upstream gets it only if it asks for scopes or injection.

Lazy adapter selection: 35 with 36, 38 and 39 as #10011's next form, under a PR number of its own, since #10011 is
closed. 36 needs 8 and the noop series' commits 9 and 11 first, and is the PR's regression guard: on a CI runner whose
only DX12 adapter is WARP, the DX12 device test cannot fail without 35 (review 4 item 8). 35's core restructuring
(`find_adapters`, `suitable_adapters` and `rank_adapters`) with 38 needs neither the HAL hook nor DX12's selection, so
it can also be proposed apart from them; 38's tests need 8. 39 follows 36, whose noop hooks it extends, and needs the
noop series' 10 as well. 37 alone.

Devices created elsewhere: 42 alone. For upstream, 43 is re-cut onto `trunk`'s `device_from_raw` (the owner's ruling,
2026-11-27) and filed with 51, re-cut the same way, as one change, so that upstream never gets 43's refusal of a device
that lacks a core feature behind the adapter's downlevel flags, which 51 replaces: 15 of 43's 36 hunks need 31's
`DeviceQueue`, 32's lock, 33's present fences or 42's test doc, and its device tests use the device-test harness of 29
to 33, so those parts stay in the fork. Here it keeps the order its code needs: after 31, whose `DeviceQueue` its
signature extends, 32, whose lock it carries, 33, whose present fences it derives from the device's features, and 42.

Per-device downlevel capabilities and validated features: 45 with 111, which fixes its format query, as the refactor
that the rest needs. 46 to 50 after 45: 48 after 46, whose locals it reads, and 47, 49 and 50 alone; of 46, only its
`device_from_raw` hunk, which reads 43's `enabled_features`, waits for 43's re-cut. They change what adapters offer or
what wgpu-hal enables, and are fixes upstream without 51 to 53. 51 after 43, whose `enabled_features` the device's flags
follow, and 46, whose member-based derivation it reuses; upstream it goes with 43, as one change (above). 52 alone: its
fix is upstream's gap too, though only 51 makes it reachable on a device whose adapter has the flag. 53 after 46 to 51:
without 46 to 50, wgpu-hal's own opening would refuse requests that it cannot satisfy by construction.

Review 5's fixes, 55 to 69: each alone, except that 56 breaks the hal API and goes with 51's
`hal::Device::downlevel_capabilities`; 58 goes after 43, whose error paths it orders; 60 after 59, beside whose rule
it sits; and 69 with 47's enable half, without which every storage-texture binding array would declare a capability
that upstream's devices never enable (`VUID-VkShaderModuleCreateInfo-pCode-08740`). 61's two changes are one: keying
the subset on the implementation alone would make wgpu-hal's own opening on a non-Apple subset implementation refuse
the requests it offers.

71 alone, a candidate PR: upstream has the same gap. On `trunk`, whose `request_adapters` applies the two steps
itself (35 moved them into `suitable_adapters`), the shared step goes there. Its unit tests need nothing of the
series; its Vulkan device test sits in the fork's `wgpu_vulkan` binary, so the PR carries the unit tests. 74 goes
with it, and so do 87, whose order upstream lacks too (strict compliance with bucketing offers nothing on
`trunk`), and 88, which states 71's claim with bucketing. 93 is upstream's gap on enumeration alone (`trunk`'s
strict filter removes `SUBGROUP` and keeps the backend's sizes), a PR of its own; its hal-path half needs 71, as
`trunk`'s `create_adapter_from_hal` applies no strict filter at all.

73 belongs to gfx-rs/wgpu#10196, whose author has the same design on a branch with no PR yet (Milk-COCO's
`surface-scaling-mode`, `a2ff635885`, read on 2026-11-16). The owner ruled "Match their branch now"
(2026-11-16): 73 has its variant `AspectRatio`, `Auto` falling through `Stretch`, `AspectRatio` and `OneToOne`,
the Metal mapping (`kCAGravityResize`, `kCAGravityResizeAspect`, `OneToOne` refused) and `Auto` configured again
without a scaling where the backend refuses the mode chosen (`hal::SurfaceError::UnsupportedScalingMode`), with
its error text and the web backend's lost surface for an explicit mode. Rebase onto that PR when it opens, or
offer it what 73 keeps that the branch lacks; where the branch has a defect, 73 keeps its fix:

- **A caller's scaling structure is never duplicated.** The branch chains its own
  `VkSwapchainPresentScalingCreateInfoKHR` beside one in the caller's swapchain creation chain, which repeats a
  structure type in the chain (the validation layer: "pNext chain contains duplicate structure types"). 73 adds
  none where the caller's chain has one.
- **A refusal keeps the caller's chain.** The branch takes the chain before it decides on the scaling, so the
  configuration that its own retry makes runs without it. 73 decides first and leaves the chain set on a refusal;
  the retry consumes it (pinned on RADV), and a null chain withdraws one that is set. The owner kept this contract,
  "Keep ours" (2026-11-17): the branch's retry loses the caller's structures, a defect that 73 fixes.
- **The Vulkan list holds for the present modes wgpu configures.** The branch intersects the support of every
  present mode the surface reports, also of those wgpu cannot configure, which can drop a mode for nothing.
- **DX12 has one function for the list and the mapping.** The branch keeps the list in `adapter.rs` and the mapping
  in `mod.rs`, and lists `Stretch` on composition swapchains, whose visual places them (the resize lane measured
  0 % stretched frames on DirectComposition): 73 lists none there. The branch's retry of a failed creation with
  `DXGI_SCALING_STRETCH`, a diagnostic for a refused scaling, is not carried: a flip-model window swapchain
  supports both listed scalings by DXGI's documentation, and a failure there is not a scaling's.
- **The gravity is defined.** `OneToOne` asks for `MIN` on both axes, the top-left corner as `DXGI_SCALING_NONE`
  places it, and `AspectRatio` for `CENTERED`; a mode is listed only with its gravity. The branch leaves
  `OneToOne` to the platform's gravity and centres `AspectRatio` where it can. The owner kept the defined
  placement, "Keep a defined placement" (2026-11-17): offer it upstream.
- **The device rule stays beside the retry.** wgpu-core validates against the device's own list
  (`hal::Device::supports_present_scaling`, for the surface), so on a device without what the modes need `Auto` asks for nothing
  and an explicit mode is a validation error before the HAL is asked.

79 departs from the branch's Metal mapping by the owner's ruling "Touch it only for an explicit mode"
(2026-11-17). The branch sets the layer's `contentsGravity` on every configuration, `Auto` included (`Auto` and
`Stretch` both `kCAGravityResize`), so the first configuration overwrites a gravity that an application set on its
own `CAMetalLayer` (`raw-window-metal` uses a view's own layer, and `Surface::from_layer` takes one), against
`raw-window-metal`'s "Semantics": a library that is handed a layer "should refrain from doing things like ...
changing its `contentsGravity`". 79 sets it only for an explicit mode. As wgpu-core resolves `Auto` to the first
listed mode, the HAL says where `Auto` keeps the surface's own placement
(`hal::SurfaceCapabilities::auto_keeps_placement`, true for Metal's surfaces), and wgpu-core configures `Auto` there
as it is. For upstream: the branch's Metal mapping should not set a gravity for `Auto`; 79 goes into 73's PR. Not
done: restoring the layer's own gravity where `Auto` follows an explicit mode (79's `Auto` changes nothing, so the
explicit mode's gravity stays). Under wgpu's Vulkan backend on Apple platforms, MoltenVK sets `contentsGravity` itself
on every swapchain, `kCAGravityResize` without a scaling structure (`MVKSwapchain.mm`, `initCAMetalLayer`; MoltenVK's
`main` at `5189f8de8`, read 2026-11-17).

Not taken from the branch: its `serde(default)` on `scaling_mode` (no backward-compatibility workarounds, the
owner's rule) and its filter of `Auto` out of a backend's list (73's backends never list it, as wgpu-hal
documents).
`trunk` enables no swapchain maintenance extension: 73's Vulkan half needs 33's enable, or the branch's own.

76 goes with 73's PR, or after it: #10196's branch has no per-device query, and wgpu-core's own validation of a
device's surfaces (`hal_capabilities_for_device`) is 73's device rule. 77 is a PR of its own, after 73: it has no
upstream issue yet, and upstream may prefer it as a DX12 extension (the resize lane's first design) to a
configuration field. It is a field here because a consumer sets the colour of a window as it sets its scaling mode,
on every backend's surface, and `supports_background_color` tells where it applies, as `scaling_modes` does.

Review 6's fixes to them go with them: 85 (Vulkan refuses before it releases the swapchain), 86 (the query loaded once)
and 89's scaling and `Outdated` notes into 73's PR, where an upstream reviewer reads the same `create_swapchain` (review
6); 89's `as_core` line with 81.

81 is a PR of its own: no issue or PR upstream gives a refused device request's reason (trunk `110b5881f`,
2026-11-17), and `Device::as_core` (`ef4d18d4b`) is the shape upstream chose for reaching wgpu-core from wgpu.

82 is a PR of its own, and departs from `trunk`'s comment on the instance's extensions: "Even though the extension
was promoted to Vulkan 1.1, we still require the extension so that we don't have to conditionally use the functions
provided by the 1.1 instance". wgpu-hal enables the extension on its own instances, but a caller's instance
(`Instance::from_raw`) need not have it, and its adapters then lost every property and feature queried through
those commands. The specification puts the commands in Vulkan 1.1 ("Provided by VK_VERSION_1_1"; the extension's are
aliases, `vk.xml`: `promotedto="VK_VERSION_1_1"`), and lets a physical device use them "when both
`VkPhysicalDeviceProperties::apiVersion` and `VkApplicationInfo::apiVersion` are greater than or equal to the version
of Vulkan that added the new functionality" (Initialization, "Extending Physical Device Core Functionality"; and
Fundamentals, "Valid Usage for Newer Core Versions"). The extension serves only what that leaves: a physical device
below 1.1, or a 1.0 instance, where it is enabled (Fundamentals, "Valid Usage for Extensions"). The decision is one
pure function per physical device (`properties2::source`), so a 1.1 instance with a 1.0 physical device takes the
extension, not core; requiring the extension in every caller would be a workaround for a core command. 82 goes upstream only with 84:
without its cap and its dependency gate, 82 would hand upstream the same gap on an instance created for 1.0,
under a commit that tightens an `unsafe` contract (review 6).

## The future of lazy adapter selection

The owner's decision 1 of review 4: keep 35 until gfx-rs/wgpu#10775 is released. That PR, open when review 4 read
it on 2026-11-14, adds a DX12 extension, on #10304's extension API, that restricts enumeration to the adapter of
one LUID. Then rebase onto it:

- drop 35's DX12 selection and `hal::Instance::request_adapter`, 36's lazy hooks, and 39, which guards the lazy
  step;
- OxQuick selects by LUID in `init_graphics`: `EnumAdapters1` order for `PowerPreference::None`,
  `EnumAdapterByGpuPreference` for `LowPower` and `HighPerformance`, software adapters only for
  `force_fallback_adapter`, and each LUID in turn until one gives an adapter (`oxquick-app` already depends on
  `windows`);
- keep 35 whole only if the released #10775 does not filter the enumeration that `request_adapter` uses.

Either way, 35's core restructuring and 38's early stop stay, as a core-only change without
`hal::Instance::request_adapter`: with `Backends::all()` and no LUID, a Vulkan adapter of the best rank still means
that DX12 and GL are never asked.

## Devices created elsewhere (commits 42, 43, 45 to 53, 55 to 69, 71, 73, 74, 76 and 104)

`Adapter::device_from_raw` takes the extensions and the features that the device was created with, and wgpu-hal
takes its paths from them, never from what the adapter offers (the owner's ruling on the consumers' decision 11):

- **The features** come from the `VkDeviceCreateInfo` that the creator gave `vkCreateDevice`, through
  `PhysicalDeviceFeatures::from_device_create_info`, or from its `VkPhysicalDeviceFeatures2` chain, through
  `PhysicalDeviceFeatures::from_enabled`, as FFmpeg's `AVVulkanDeviceContext::device_features` and libplacebo's
  `pl_vulkan_import_params::features` give them. Both read the Vulkan 1.1, 1.2 and 1.3 structures as well as the
  extensions' own, and a `VkPhysicalDeviceFeatures2` anywhere in the chain (`ash`'s `push_next` prepends); a
  structure given twice, which Vulkan forbids, enables what either copy enables. wgpu-hal's own opening passes
  the `PhysicalDeviceFeatures` it enabled.
- **The paths with a fallback:** without `timelineSemaphore` (and Vulkan 1.2 or its extension), binary fences;
  without `robustBufferAccess2` or `robustImageAccess`, bounds checks that Naga injects (robustness2 counts only
  where the physical device reports its properties, which the workaround for outdated Intel drivers clears); without `shaderZeroInitializeWorkgroupMemory`,
  zero-initialization that Naga polyfills; without `swapchainMaintenance1`, the teardown that waits for the queue;
  without `multiDrawIndirect`, single draws; without `shaderIntegerDotProduct` or `shaderInt8`, no such SPIR-V
  capabilities; without `storageInputOutput16`, 16-bit I/O through 32-bit types. Image view usage, image format
  lists and the `NONE` store op follow the device's extensions.
- **The downlevel capabilities** are the device's own (commit 51): `hal::Device::downlevel_capabilities`, which
  wgpu-core validates the device against, and `wgpu::Device::downlevel_capabilities`. A Vulkan device has its
  adapter's, but without the flag of each of `independentBlend`, `sampleRateShading`, `imageCubeArray`,
  `samplerAnisotropy`, `fragmentStoresAndAtomics`, `depthBiasClamp` and `fullDrawIndexUint32` that it was not
  created with, and with `READ_ONLY_DEPTH_STENCIL` and `SURFACE_VIEW_FORMATS` from its extensions
  (`Adapter::device_downlevel_capabilities`); never with a flag its adapter lacks, which wgpu-core enforces for
  every backend, as for an adapter whose capabilities a hal user narrowed. wgpu-core then refuses what would use a missing feature, naming
  the flag (independent blending, a depth bias clamp, writable storage in fragment shaders, sample-rate shading
  and cube array textures in shaders, and cube array views, commit 52), or takes the path without it (a sampler's
  anisotropy is clamped to 1). A device that wgpu-hal opens has its adapter's. FFmpeg's devices, which enable
  only `fragmentStoresAndAtomics` of the seven, open with the other six flags cleared.
- **The requested features** are checked (commit 53): `device_from_raw` refuses one that the device's extensions
  and features do not give, naming it, before taking the device. `Adapter::device_features` gives those it has,
  with the derivation that gives an adapter's offer, so that a caller requests only those.
  `CORE_FEATURES_AND_LIMITS` follows the device's downlevel capabilities, which a device without one of the seven
  lacks. wgpu-hal's own opening checks the device it would create before creating it, and fails with an error.
- **The descriptor's features** are checked too (commit 56): `create_device_from_hal` refuses a feature of its
  `DeviceDescriptor` that the hal device was not opened with (`hal::Device::features`), by name, and validates the
  rest as `request_device` does, but not against the adapter's features: a raw device may have features its adapter
  does not offer, such as timestamps on a queue family other than the one the adapter's offer is taken from.
- **On an error, `device_from_raw` has not taken the device** (commit 58): the caller still owns it, and its drop
  callback is dropped uncalled.
- **A surface** is configured only on a device with `VK_KHR_swapchain` whose queue family can present to it (commit
  68); a device created elsewhere without either gets a `SurfaceError`. A DXGI swapchain also needs timeline
  semaphores, `VK_KHR_external_memory_win32` and `VK_KHR_external_semaphore_win32` of the device for its interop,
  which the instance checks per adapter only: a device without one is refused, naming what it lacks, before the
  configured swapchain is released (commit 104).
- **A wrapped adapter** (`create_adapter_from_hal`) offers what enumeration offers of it (commit 71): with
  `VALIDATION_INDIRECT_CALL`, which an instance made from a hal instance always has, its buffer limits fit indirect
  validation, so a device that requests the adapter's limits gets limits its validation supports. It is taken as
  given (the owner, 2026-11-16: "Keep accepting them"): one that enumeration would not offer, for alignments that
  are not powers of two or, under strict compliance, without `CORE_FEATURES_AND_LIMITS`, is the caller's
  responsibility, as its documentation says (commit 74).
- **Present scaling** (commit 73): an adapter lists its surfaces' scaling modes for the devices it opens itself. A
  Vulkan device created without `swapchainMaintenance1` cannot use them with a Vulkan swapchain
  (`VUID-VkSwapchainPresentScalingCreateInfoKHR-swapchainMaintenance1-10154`): its
  `hal::Device::supports_present_scaling` is false for such a surface, and wgpu-core configures the surface as if
  it listed none, so `Auto` asks for nothing and an explicit mode is a validation error. The DXGI swapchain of the
  Vulkan backend needs nothing of the device: a DXGI surface keeps its modes on any device. `Surface::get_capabilities_for_device`
  (commit 76) gives that list beforehand: the capabilities against which `configure` validates for the device.
- `fullDrawIndexUint32`, behind `DownlevelFlags::FULL_DRAW_INDEX_UINT32`, is enabled on wgpu-hal's own devices
  where offered, and a device has the flag only with it (the owner's decision on review 5): "If a feature is
  supported by a physical device, it must be enabled when creating a VkDevice in order to use its associated
  functionality" (the Features chapter), though the limit it stands for, `maxDrawIndexedIndexValue`, is reported
  the same either way; Dawn enables it on every device. wgpu-core cannot validate index values, so a device
  without it refuses nothing: indices above 2^24 - 1 there are the application's responsibility.

### What each feature needs

Where the mapping was not an inverse, what each feature needs of a device now (commits 46 to 50); the derivation
reads exactly these, and wgpu-hal enables them for a request:

- `TEXTURE_COMPRESSION_BC_SLICED_3D` and `TEXTURE_COMPRESSION_ASTC_SLICED_3D`: their family's formats,
  `textureCompressionBC` or `textureCompressionASTC_LDR`, which a request for them enables (WebGPU's feature
  dependencies make the sliced features imply the families'), and every format of the family has 3D images on
  the physical device as wgpu creates them: sampled and copied, with and without `MUTABLE_FORMAT`.
- `TEXTURE_INT64_ATOMIC`: `VK_EXT_shader_image_atomic_int64` and `shaderImageInt64Atomics`.
- `EXPERIMENTAL_RAY_QUERY`: `VK_KHR_deferred_host_operations`, `VK_KHR_acceleration_structure`,
  `VK_KHR_buffer_device_address` and `VK_KHR_ray_query`, with `accelerationStructure`, `bufferDeviceAddress` and
  `rayQuery`. `EXPERIMENTAL_RAY_TRACING_PIPELINES`: the first three extensions and features, with
  `VK_KHR_ray_tracing_pipeline` and `rayTracingPipeline`, and `VK_KHR_spirv_1_4` before Vulkan 1.2.
  `ACCELERATION_STRUCTURE_BINDING_ARRAY`: what ray queries need, with
  `descriptorBindingAccelerationStructureUpdateAfterBind`. `EXTENDED_ACCELERATION_STRUCTURE_VERTEX_FORMATS`: the
  first three extensions and features. `EXPERIMENTAL_RAY_HIT_VERTEX_RETURN`: those, with
  `VK_KHR_ray_tracing_position_fetch` and `rayTracingPositionFetch`. Before Vulkan 1.2, acceleration structures also
  need Vulkan 1.1 and `VK_EXT_descriptor_indexing`, and ray queries `VK_KHR_spirv_1_4` with
  `VK_KHR_shader_float_controls` (commit 63).
- `EXPERIMENTAL_MESH_SHADER` and `EXPERIMENTAL_MESH_SHADER_POINTS`: `VK_EXT_mesh_shader`, `meshShader` and
  `taskShader`, and `VK_KHR_spirv_1_4` before Vulkan 1.2. `EXPERIMENTAL_MESH_SHADER_MULTIVIEW`: those, with
  `multiviewMeshShader` and `multiview`.
- `MULTIVIEW` and `SELECTIVE_MULTIVIEW`: `multiview`, and `VK_KHR_multiview` before Vulkan 1.1.
- `SUBGROUP`, `SUBGROUP_VERTEX` and `SUBGROUP_BARRIER`: `subgroupSizeControl`, and
  `VK_EXT_subgroup_size_control` before Vulkan 1.3, beyond the subgroup operations and stages the physical device
  supports; on a device with `SHADER_F16`, `SHADER_I16` or `SHADER_INT64`, `shaderSubgroupExtendedTypes`, and
  `VK_KHR_shader_subgroup_extended_types` before Vulkan 1.2 (commit 59); on a device with mesh shaders, the task and
  mesh subgroup stages (commit 60).
- `EXPERIMENTAL_COOPERATIVE_MATRIX`: `VK_KHR_cooperative_matrix` and `cooperativeMatrix`, with
  `vulkanMemoryModel` and `vulkanMemoryModelDeviceScope`, and `VK_KHR_vulkan_memory_model` before Vulkan 1.2.
- `TEXTURE_FORMAT_NV12` and `TEXTURE_FORMAT_P010`: Vulkan 1.1, or `VK_KHR_sampler_ycbcr_conversion` with
  `VK_KHR_bind_memory2` and `VK_KHR_get_memory_requirements2`, which it requires (commit 63), and no
  `samplerYcbcrConversion`, which only conversion objects need.
- `TEXTURE_BINDING_ARRAY` and `STORAGE_RESOURCE_BINDING_ARRAY`: the descriptor indexing features wgpu-hal uses
  for every binding array, and the dynamic indexing of sampled images, and of storage buffers and storage images.
  `BUFFER_BINDING_ARRAY`: the descriptor indexing features; it enables uniform buffers' dynamic indexing where
  offered, and does not need it (residual behaviour).
- `TEXTURE_COMPONENT_SWIZZLE` and `MULTISAMPLE_ARRAY`: on an implementation that lists
  `VK_KHR_portability_subset`, which wgpu-hal's devices enable there (commit 61), its `imageViewFormatSwizzle` and
  `multisampleArrayImage`; `POLYGON_MODE_POINT` there, its `pointPolygons`.
- `SHADER_INT64_ATOMIC_MIN_MAX`: `shaderBufferInt64Atomics`; `SHADER_INT64_ATOMIC_ALL_OPS`: with
  `shaderSharedInt64Atomics` (commit 62); both with `VK_KHR_shader_atomic_int64` before Vulkan 1.2.
- The features promoted to core (16-bit storage, `shaderFloat16`, 64-bit atomics, descriptor indexing,
  ASTC HDR): their extension before the promotion. An adapter queries their structures by version as well (commit
  57).

A request enables five things beyond need, which the derivation does not require: `maintenance4` with the mesh
shader features (its only gate is the `LocalSizeId` execution mode, VUID-RuntimeSpirv-LocalSizeId-06434, which
Naga does not emit; the reason is not recorded), `storageInputOutput16` with 16-bit types where offered (Naga
polyfills it), `shaderUniformBufferArrayDynamicIndexing` with buffer arrays where offered, and
`VK_KHR_shader_atomic_int64` and `VK_EXT_texture_compression_astc_hdr` on the versions that have them in core.

## Already upstream, not carried

- **The surface configuration lock and wait:** gfx-rs/wgpu#10296 (`91fe2f959`) holds `Surface::presentation`
  across `configure`, accepts submissions made during the wait, and destroys the acquired texture.
  gfx-rs/wgpu#10426 (`0ea906f07`) fixes the rank graph.
- **The front end's texture descriptors:** gfx-rs/wgpu#10100 (`95c30b295`) has `CoreTexture` hold the
  `Arc<Texture>` and read its descriptor. `VENDORED.md`'s `SurfaceOutput` and `dispatch` changes are not
  ported.
- **The queue exclusion:** gfx-rs/wgpu#10675 (`64bd5d5ab`, in the base) holds `Device::command_indices` around every HAL
  surface (un)configure and `Queue::drop`'s wait. That fixes the Vulkan `vkDeviceWaitIdle` race and the DX12
  idle fence shared by a device's surfaces. Commit 25 documents both; commit 26's `two_surfaces` tests them.
- **Lock ranks:** `trunk` already has the edges `VENDORED.md` added, plus #10675's. Commit 14 removes the
  `DEVICE_LOST_CLOSURE` rank (the closure's mutex is now unranked, like the error sink's). Commit 22 lets
  `SURFACE_PRESENTATION` be followed by the command allocator, the indirect validation buffer pool and a
  buffer's map state, which a failed preparing submission locks as it drops its command buffers and pending
  writes under the surface's lock.
- **Lock validation's lint and `std` (rows 4 and 5 before the rebase onto `60cef2be8`):**
  gfx-rs/wgpu#10964 (`722933f39`) makes 4's change, expecting the lock guards' saved field unused only
  with lock validation; gfx-rs/wgpu#10972 (`f62d5ed59`) fixes the build without `std` that 5 fixed, by
  taking the vanilla locks without `std` where 5 required it.
- **`PreviousOutputExists`:** dropped by the owner's rule. `trunk` destroys the acquired texture when
  configuring, as WebGPU does, and the branch keeps that. `trunk` still declares
  `ConfigureSurfaceError::PreviousOutputExists` but never returns it.

## Differences from `VENDORED.md` §2

- **Every resize recreates the swapchain** (first review, item 7). `trunk`'s `configure` always unconfigures
  the HAL surface before configuring it for the same device (from #10296; #10675 keeps it), so DX12's
  `ResizeBuffers` arm is unreachable and Vulkan never gets an `oldSwapchain`. The vendored copy reused the
  swapchain. Possible flicker, black frames or slower resizes; untested on hardware. **Check in the window
  slot** with a live resize of `arengine-demo` on DX12 and Vulkan.
- **A GPU wait that times out while configuring:** the vendored copy returned `GpuWaitTimeout` and logged it in
  drop. Commit 12 does the same, and keeps the surface's configuration, since the GPU may still use its
  textures. A texture still acquired is destroyed and given back to the HAL all the same, as when configuring
  succeeds. Unconfiguring and dropping log it and release the surface all the same.
- **Presenting a texture that the application destroyed** is a validation error (`TextureDestroyed`); its image
  is given back. The vendored copy silently swallowed `Lost`.
- **Callbacks:** the vendored copy deferred them site by site. Commits 14 and 16 queue all of them on the
  instance and deliver them at the end of the calls listed in `wgpu::Device::poll`'s documentation, and of
  every call that reports an error. A callback can therefore run inside any of those calls, on any thread, for
  any device of the instance: an application lock held across `present` or `submit` and taken by a callback
  deadlocks.

## Differences from `VENDORED.md` §1 and §4

- **One filter, not two** (commit 35). The PR, and so `VENDORED.md` §1, added `validate_requested_adapter`, a
  second copy of `request_adapter`'s per-backend filter, with a note to keep the two in sync. `trunk` has since
  moved that loop into `request_adapters` (`303def541`, 2026-10-26). Commit 35 makes the filter one function and
  the ranking another, used by `request_adapters` for every adapter and by `request_adapter` for each backend's
  selection first. A selection that does not suit the request records no reason, and the enumeration that
  follows records the backend's, as in the PR.
- **Which calls select lazily:** only `request_adapter`, as in the PR. `request_adapters` and
  `enumerate_adapters` expose every adapter.
- **Backends asked only until the result is certain** (commit 38, review 4's decision 2): the PR asked every
  backend, so DX12 created a device for its selection even when an earlier backend's adapter was certain to win.
  `request_adapter` now stops asking once it has an adapter that no later backend's adapter can rank before. 35
  keeps the PR's behaviour.
- **No selection for a surface that the backend has none for** (commit 39): the PR asked such a backend too, for a
  selection that could only be dropped.
- **Documentation:** wgpu-hal's `Instance::request_adapter` keeps `VENDORED.md`'s "should … may follow a native
  preference order", and states DXGI's preference as Microsoft documents it: integrated, discrete and external
  GPUs by class, with no word on how DXGI decides the class, and which a per-app GPU preference in Windows'
  graphics settings can supersede. wgpu-core's and wgpu's `request_adapter` now say that for `LowPower` and
  `HighPerformance` DX12's selection follows DXGI's order, so it can be another adapter of the same device type
  than a full enumeration ranks first, or, under a per-app GPU preference, an adapter of another type, and that
  with other backends a Vulkan adapter of the type the preference ranks first is still returned, so the per-app
  preference has no effect there (review 4's option A); that DX12 creates devices only for the adapters it tries
  up to its selection; and that the backends are asked in order only until no later one can outrank the adapter
  found. The PR said none of this.
- **The PR has not moved on** since the backport: upstream closed it at the three commits `VENDORED.md` backports
  (`d653d46a3`).
- **§4's tests** are where wgpu keeps such tests, not in a crate of their own:
  - `lazy_adapter` is the `lazy_adapter` module of `tests/tests/wgpu-validation/api/instance.rs`: noop tests in the
    CPU suite (commits 36 and 39), three of them with a surface, and `device_tests` on real adapters (commit 35,
    with 38's and 39's additions), which skip where there is no adapter of their kind. `VENDORED.md`'s open item,
    that its test passed on the pristine copy too, is answered: the DX12 test checks which adapters DX12 exposed,
    against DXGI and DX12's telemetry, and fails at the base, which exposes them all; the noop counters see the
    lazy step. The vendored test's rank check stays for `None`, which selects the first adapter enumerated, and
    for `force_fallback_adapter`, which selects a `Cpu` one. For a preference it is relaxed (option A): a device
    type other than that of the full enumeration's first adapter is printed, not failed, since a per-app GPU
    preference can choose it.
  - `web_request_adapter` is `tests/tests/wgpu-gpu/web_request_adapter.rs`, a `wasm_test` module of the wasm gpu
    tests. Its expectations are derived from `trunk`'s `webgpu.rs` and compare the whole `NotFound`; without
    `navigator.gpu` they also check the requested and supported backends.
  - `examples/startup_trace` is not carried: it is a measurement tool, not an example of wgpu's API, and
    `benches/` holds criterion benchmarks. The startup measurement used a probe outside the repository.
  - `surface_configure_race` stays dropped: `configure_race` covers it.

## Residual behaviour

- **No application callback runs under a wgpu-core lock**, by construction: only `PendingCallbacks::deliver`
  calls them, at the close of an outermost scope, and it asserts with lock validation that no lock is held.
  What remains outside that function:
  - the uncaptured error handler is called directly, inside the call that reported the error, outside the
    callback scopes so that its own calls deliver; every error report asserts that no lock is held;
  - `Device::drop` drops the application's closures and handler where the last reference to the device goes;
    wgpu-core's own references go with no lock held, which lock validation asserts;
  - callbacks still queued when the instance is dropped are dropped uncalled, which the drop asserts happens
    with no lock held. webgpu.h and Dawn call them with `CallbackCancelled` instead; wgpu has no such status for
    work-done callbacks. A device lost in a call that neither reports an error nor delivers callbacks
    (recording a pass, which reports at `end`) waits for the next call that delivers;
  - a callback that panics unwinds out of the call that delivered it, once that call's work is done, and a panic
    in a callback that `Queue::drop` delivers leaks the queue's allocation.
- **The assertions** above exist only with lock validation, which is on in wgpu's own debug builds and CI and
  off in applications that do not set the cfg.
- **A `SurfaceTexture` held across `configure`:** `trunk`'s behaviour, kept (first review, owner decision 2):
  configuring destroys its texture, and presenting it afterwards reports `NothingToPresent`, a validation error.
  Dropping it reports a validation error too, except while unwinding (commit 19), where it is logged.
- **A `SurfaceTexture` dropped while unwinding while another thread holds the snatch lock** (a submission, a
  poll, a mapping, encoding, an `as_hal` guard): the release cannot wait, so its texture stays usable, and its
  image acquired, until the next acquisition or configuration gives it back. A clone of the texture can be used
  meanwhile; configuring gives it back before it waits for the GPU. An `as_hal` guard held by the unwinding
  thread itself aborts the process under lock validation, a misuse the `as_hal` documentation forbids.
- **A write to a surface texture is a submission of its own** (commit 21): about 0.5 µs more per write on noop,
  one real submit on hardware. Batch such writes, or write to another texture and copy it.
- **Submitting from several threads on one device** costs about 9% more since commit 16 completed callback
  delivery. Measured on eddy2lnx (Ryzen 9950X, noop backend, release build, four threads submitting empty
  batches on one shared device, median of 7 processes): 1,175 ns per submit against 1,081 ns at commit 15 with
  the threads on one CCD, and 3,063 ns against 2,833 ns across two CCDs. Verifier 03's sketch of the atomic
  fast path alone measured the same, 1,174 ns against 1,073 ns. The cause is not established. The owner
  accepted this cost on 2026-11-11.
- **Vulkan's discarded image** (commit 7) is handed out again without a new `vkAcquireNextImageKHR`, so an
  `OUT_OF_DATE` after a resize shows up one frame later, and `wgpu` drops the `Outdated` that a present
  returns. `discard_texture` returns a `Result` that can no longer fail on Vulkan.
- **Resizing through the fallback teardown is slow on AMD's integrated GPUs** (the window gate, 2026-11-12/13).
  A device without `swapchain_maintenance1` waits for its queue to become idle, under the queue lock, at every
  swapchain rebuild (commit 29), and every resize rebuilds it (`trunk`'s `configure`). On Windows' AMD Radeon iGPU,
  which lists neither maintenance1 extension, the cube's live resize ran at about one frame per second, which
  matches wgpu-core's 1 s acquire timeout. On eddy2lnx's RADV under X11, commit 32's build (always the fallback)
  made 138 `xdotool` resizes in 30 s against 332 at the tip (present fences). Not bisected. The owner
  (2026-11-13): ledgered, to be fixed eventually; the AMD iGPU is not a target now.
- **GL bindings** (commit 3): the binding-to-slot table is now kept per pass kind and cloned into each program
  cache key, about 4 times the memory of the old table for huge binding numbers, which GL's
  `max_bindings_per_bind_group` of `u32::MAX` allows. Passthrough GLSL with hard-coded bindings shifts for
  layouts with bindings of the other pass kind or visible to no stage. The combined binding-point limits are
  still not queried.
- **A device created elsewhere opens with what it was created with** (commits 51 and 53): without one of the six
  downlevel core features, it opens without the matching flag; a request for a feature it was not created for is
  refused, by name. FFmpeg's own devices open without six flags: its `device_features_copy_needed` enables none
  of `imageCubeArray`, `independentBlend`, `samplerAnisotropy`, `sampleRateShading`, `depthBiasClamp` and
  `fullDrawIndexUint32` (read 2026-11-15).
- **Offers that narrow** (commits 47 and 50, kept by the owner on review 5): an adapter without the dynamic
  indexing of sampled images no longer offers texture arrays, one without that of storage buffers and storage
  images no longer offers storage resource arrays, and one without 3D images of every BC format no longer offers
  `TEXTURE_COMPRESSION_BC_SLICED_3D`. Review 5's 59 and 60 narrow the subgroup features: on an adapter with 16- or
  64-bit shader types but without `shaderSubgroupExtendedTypes`, and on one with mesh shaders but without the task
  and mesh subgroup stages; 57 and 62 widen `TEXTURE_COMPRESSION_ASTC_HDR` and `SHADER_INT64_ATOMIC_MIN_MAX`. No
  adapter here changes: `wgpu-info` at the tip offers what it offers at `e7c9c5d98`, on every adapter here and on
  eddy2lnx.
- **Uniform-buffer and dynamic-offset binding arrays stay accepted** as at `e7c9c5d98`, the owner's ruling on
  review 5 ("Keep today's leniency"): wgpu-core lets a uniform buffer array through with `BUFFER_BINDING_ARRAY`
  alone, and counts no array binding as a uniform or dynamic-offset buffer, and wgpu-hal marks every array
  binding `UPDATE_AFTER_BIND`. The known gap the owner chose to keep:
  `VUID-VkDescriptorSetLayoutBindingFlagsCreateInfo-descriptorBindingUniformBufferUpdateAfterBind-03005` (a
  uniform buffer array without `descriptorBindingUniformBufferUpdateAfterBind`, which no binding-array feature
  needs) and `VUID-VkDescriptorSetLayoutCreateInfo-descriptorType-03001` (a dynamic-offset array with
  `UPDATE_AFTER_BIND`, which no feature allows). wgpu's docs contradict each other here: `BUFFER_BINDING_ARRAY`'s
  shows a uniform buffer array, while `UNIFORM_BUFFER_BINDING_ARRAYS` ("Supported platforms: None") and
  `BindGroupLayoutEntry::count` say uniform and dynamic-offset buffer arrays are not supported.
- **Naga declares the binding-array indexing capabilities** (commit 69), and wgpu-hal allows those of the
  features the device was created with. Uniform buffer arrays are the exception, by the owner's ruling on review 5:
  on a device without uniform buffers' dynamic or non-uniform indexing, such an array indexed so is written without
  the capability, against `VUID-StandaloneSpirv-UniformBufferArrayDynamicIndexing-10127` and
  `VUID-RuntimeSpirv-UniformBufferArrayNonUniformIndexing-10134`, part of the known gap above. Other users of
  `naga::back::spv::Options::capabilities` must allow the new capabilities, or writing fails with
  `MissingCapabilities`.
- **Lazy adapter selection** (commits 35, 38 and 39):
  - For `LowPower` and `HighPerformance`, DX12 follows DXGI's preference order, so `request_adapter` need not
    return `request_adapters`' first adapter: it can return another adapter of the same device type, or, where a
    per-app GPU preference in Windows' graphics settings supersedes the requested one, an adapter of another type.
    This is option A, the owner's decision 3 of review 4: it follows Windows and Dawn, and OxQuick's
    `GpuPreference`, which maps to `DXGI_GPU_PREFERENCE_*`. With Vulkan in the instance, a Vulkan adapter of the
    preferred type still wins, so the Windows setting is lost there. `None` selects what a full enumeration ranks
    first.
  - A selection that does not suit the request (a surface it cannot present to, a limit bucket it does not fit,
    `adapter_allowed`'s checks) is dropped and the backend enumerated: that adapter's device is created twice, and
    so is each adapter's that DX12 tried before it. When no adapter DX12 tries exposes, each is tried twice.
    Without DXGI 1.6 (Windows 10 before 1803), DX12 declines `LowPower` and `HighPerformance`, which are
    enumerated as before; `None` still selects lazily in `EnumAdapters1` order.
  - With several backends, the backends are asked in order until one has an adapter that no later backend's can
    rank before (commit 38). So DX12 still creates a device for its selection when the earlier backends have no
    adapter of the best rank, even if one of theirs then wins a tie with it. OxQuick requests DX12 alone on
    Windows.
  - `wgpu_hal::Telemetry::d3d12_expose_adapter` now reports only the DX12 adapters that `request_adapter` tries.
    Firefox's telemetry counts them (per review 4, from summaries of its source): it would see fewer, and with
    `force_fallback_adapter` only the software adapters. None of the owner's consumers uses it.
- **A texture barrier into `PRESENT` or `UNINITIALIZED` waits at `TOP_OF_PIPE`** (`map_texture_usage_to_barrier`,
  as on `trunk`), which in a destination mask means every stage of every later command on the queue, with no
  access: valid, but later work waits for the barrier's source stages. Nothing on the queue reads a presented
  image; the submission's semaphore signal orders the presentation, so `BOTTOM_OF_PIPE` (no stage, 96's
  destination floor) would do. A performance question, not a validity one, left as `trunk` has it.

## Open, ledgered

The owner's decisions on review 5's open questions (2026-11-16). Kept as they are: Naga's leniency for uniform buffer
arrays (69), the subgroup stage rule in the derivation (60), the error of wgpu-hal's own opening (53) and 69's place
at the end of the series. Ledgered:

- **A device's own alignments.** wgpu-core takes a device's `Alignments` from its adapter, also for a device created
  elsewhere. Since 43 relies on robustness2 only where the physical device reports its properties, the adapter's
  `uniform_bounds_check_alignment` is never below what a device's bounds checks need: it can only over-pad lazy
  initialization, which the init tracker clips. A known over-pad; a `hal::Device` accessor for the device's own
  alignments, as 51 did for downlevel capabilities, is ledgered (review 5 item 2's optional part).
- **48's doc line.** `EXTENDED_ACCELERATION_STRUCTURE_VERTEX_FORMATS` does nothing without
  `EXPERIMENTAL_RAY_QUERY` or `EXPERIMENTAL_RAY_TRACING_PIPELINES`, as wgpu-core creates acceleration structures
  only with one of them; its doc says so with 48's next change (review 5, decision 3).
- **N2, the "all six" descriptor-indexing rule** (review 5): every binding-array feature needs each descriptor
  indexing member that wgpu-hal enables for binding arrays, though update-after-bind is set per binding, so a device
  without `shaderStorageImageArrayNonUniformIndexing` offers no binding array at all. Deriving each feature from its
  own members would widen offers on such devices; ledgered as untestable here.

Decided since: **a wrapped adapter's admission** (71). The owner, 2026-11-16: "Keep accepting them".
`create_adapter_from_hal` takes the adapter it is given, and commit 74 documents that one enumeration would not
offer is the caller's responsibility.

Decided since too: **R1b's five** (the owner, 2026-11-17). The swapchain chain's contract and Vulkan's defined gravity
are kept (73's upstream notes above), R2 stays a configuration field (77), Metal's layer is left alone under `Auto`
(79), and 77's colour reaches DXGI as its sRGB-encoded components, as one check showed (closed):

- **77's colour on a display: the `#808080` probe frame** (closed). The resize lane ran it on 2026-11-17
  (`OXQ-resize-smoothness.md` §8.8.5): wgpu's cube at `024bdca1c` on the RTX 5090 (DX12, driver 32.0.16.1692), an SDR
  desktop (8 bits per colour, SDR white 80 nits), a window's flip-model swapchain (`DXGI_SWAP_EFFECT_FLIP_DISCARD`,
  `DXGI_SCALING_NONE`, `B8G8R8A8_UNORM`, Fifo) with `background_color` `#808080`. `GetBackgroundColor` read back
  `[0.21586053, 0.21586053, 0.21586053, 1.0]`, and a capture of the desktop (`BitBlt`, `CAPTUREBLT`) read the uncovered
  strip `#373737` at three points, twice, and `#000000` without a colour, twice: the composition takes the components as
  encoded values. By the owner's criterion, 77 gives DXGI the sRGB-encoded components, which its DX12 unit test
  (`a_background_color_is_given_to_dxgi_encoded_and_opaque`) and the `scaling_modes` trial expect. A window capture
  (`Windows.Graphics.Capture`) shows no background colour at all.

Review 6's open points (2026-11-17), recorded, none built:

- **Metal's threading** (79): `setContentsGravity`, like the existing `setOpaque` and `setColorspace`, runs on the
  thread that calls `configure`. Apple says implicit transactions "are committed automatically when the thread's
  runloop next iterates" (`CATransaction`), and not what happens on a thread without one. A Metal run on a non-main
  thread settles it.
- **The bucket order** (87, decided): the other way to fix strict compliance with bucketing judges each bucket in its
  strict form against the adjusted adapter. It would give a device without `SUBGROUP` an uplevel bucket under strict
  compliance only (one that it does not get without), change `limits::apply_limit_buckets`' signature (it would need
  the instance's flags), and leave the two paths recording different raw capabilities. The owner kept 87's order,
  "Bucket, then strict" (2026-11-18).
- **Subgroup sizes under strict compliance** (decided, 93): the strict filter removed `SUBGROUP` and left the
  backend's sizes, or the bucket's (`m1`: 4 to 64). The owner: "WebGPU's 4 and 128" (2026-11-18).
- **A new Vulkan swapchain leaked on an error** (older, found by review 6's verifier E4): `create_swapchain` makes
  the swapchain's images, fence and semaphores after `vkCreateSwapchainKHR`, and their three error returns drop the
  new swapchain's handle without destroying it.
- **A feature structure left chained** (older, verifier E9): an `open_with_callback` callback that drops an extension
  leaves that extension's feature structure in the `vkCreateDevice` chain, which is built before the callback.
- **84's cap on the DRM surface's path** has no pin here: it needs a DRM display (84's `drm_site` mutant passes every
  test here). The adapter's cap is pinned by its stored version on every GPU.
- **77's colour on an HDR or wide-colour desktop**: what the composition makes of the encoded components was not
  measured.

From the coordinator's list for this lane (2026-11-16), each recorded, none built:

- **A hal device's enabled Vulkan features** (the owner: "Ledger it"). `vulkan::Device` gives no
  `PhysicalDeviceFeatures` it was created with (`hal::Device::features` gives wgpu's), and `PhysicalDeviceFeatures`
  is not `Clone`, so wgpu-interop cannot gate its timelines on `timelineSemaphore` for an arbitrary
  `wgpu::Device` (`WGPU-consumers-move.md`, fix round 2, item 8). An accessor, as 51 and 56 gave the device's
  downlevel capabilities and features, would need `PhysicalDeviceFeatures` to be clonable or summarized.
- **A refused submit's Metal signal** (the owner: "Ledger them"). The refused-submit sweep's Apple and VideoToolbox
  sites need wgpu-hal to take back a Metal shared-event signal that it staged for a submission it then refused.
  A fork change to wgpu-hal's Metal queue, not built.
- **naga's override revalidation** (gfx-rs/wgpu#7793, open; `VENDORED.md`'s "Known issues left as they are").
  `naga::back::pipeline_constants::process_overrides` runs on every pipeline whose module has an `override`
  reachable from the entry point. It re-evaluates each function's expressions into a new arena, and when a `let`
  bound to a constant expression has a component that meets a runtime value, the folded component lands outside
  its `Emit` range: the closing revalidation fails with `ExpressionAlreadyInScope`, and `create_render_pipeline`
  reports it. The function need not use the override. The repro, which the owner ruled not to fix here, is this
  module through `process_overrides` (verified 2026-10-16 on the vendored 30.0.1 copy; its file,
  `local-tests/pending/override_let_revalidation.rs`, goes with `vendor/wgpu`):

  ```wgsl
  override k: f32 = 0.0;

  @fragment
  fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
      let s = vec2<f32>(1.0, 2.0);
      return vec4<f32>(s.x + p.x + k);
  }
  ```

  A module whose overrides are unreachable passes, and so does a `let` component that meets only constants.
  face-masks-rs's baker refuses an `override` in an author's shader meanwhile; when #7793 is fixed, the repro
  passes, and that refusal can go.
- **`VENDORED.md`'s other known issues**, against the fork: `wgpu_validate_locks` rank violations, fixed on `trunk`
  (the fork's suites run with lock validation); destroying an acquired surface texture, fixed by commit 23; dropping
  a clone of a `SurfaceTexture`, which discards whichever texture is acquired by then, still open (the proposal
  below, not carried); `wgpu-types`' unit tests warning about unused `Serialize` and `Deserialize` imports without
  `serde`, still so.
- **`VENDORED.md`'s unverified drafts and probes** (`local-tests/pending/`, uncompiled), against the fork's tests:
  configuring while a texture is acquired (`trunk`'s behaviour, kept: `configure_destroys_the_acquired_texture`),
  acquiring twice (`acquiring_while_acquired_takes_no_image`), the held views
  (`configure_destroys_the_views_of_held_textures` and the window trial `held_views`), a write before a discard
  (`a_write_to_a_texture_is_submitted_before_discarding_it`) and the cross-thread configure race
  (`configure_race`) have fork tests; the stale descriptor's fix is `trunk`'s (the descriptor from core, #10100).
  Three have none: dropping a surface while a texture is acquired and another thread submits, two threads
  presenting clones of one texture at once, and the lazy-adapter log probe. Review 5's items 4, 6 and N2 are
  above.

## Proposal: texture-aware present, discard and release (first review, owner decision 2, not carried)

`wgpu-core`'s `present`, `discard` and `release` act on the surface's current texture, not on the caller's.
So a `SurfaceTexture` superseded by `configure` reports an error on present, and after a re-acquire, a stale
handle's discard or present acts on the **new** frame: it discards or presents the wrong one, without any
error. The proposal (first review, report 06, about a day, additive):

- each surface texture gets a state set under the surface's lock (`Acquired`, `Presented`, `Discarded`,
  `Superseded`; `configure` sets `Superseded`);
- new entry points that name the texture: `present_texture`, `discard_texture` and `release_texture`. Presenting
  a superseded texture returns `Ok(Status::Outdated)`, as a retired Vulkan swapchain does; presenting twice is
  a validation error; discarding and releasing anything but the acquired texture do nothing;
- `wgpu`'s `CoreSurfaceOutputDetail` keeps the texture and calls them; `present()`, `discard()` and
  `release()` keep their webgpu.h semantics for `deno_webgpu`, `player` and wgpu-native.

Raise it upstream as an issue citing gfx-rs/wgpu#10296, #9900 and #9360, then a PR. Carry it only if upstream
takes it, or if a product starts configuring from a thread other than the presenting one.

## Recorded, not ours

- **`deno_webgpu`** caches its surface texture and clears it only after a successful present. A configure,
  unconfigure or resize between `getCurrentTexture` and `present` leaves the context stuck: every later
  `getCurrentTexture` returns the destroyed texture, and every `present` fails. The spec's "expire the current
  texture" says configuring must clear it. A 3-line upstream fix; `deno_webgpu` is not ours.
- **`VENDORED.md` §5** still says the GL fix concerned textures that "the compute stage alone" reads. The
  vendored copy is read-only here; the owner corrects it.

## Raw submitters on wgpu's queue (commits 28 to 33)

Code that submits to wgpu's `VkQueue` itself, such as OxiVideo's FFmpeg and Vulkan Video lanes on a shared
device or an OpenXR runtime in `xrEndFrame`, serializes with wgpu through wgpu-hal's queue lock,
`wgpu_hal::vulkan::QueueLock`:

- wgpu-hal takes it innermost around exactly `vkQueueSubmit`, `vkQueuePresentKHR` and `vkQueueWaitIdle`, for
  the length of that call. Before each idle wait, wgpu-core waits on the fence for wgpu's own submissions with
  no lock held, then checks under `command_indices` that none came since (commit 28). So the lock is never held
  across a wait for wgpu's work, which could wait on a semaphore that the other code signals.
- The application gives its own lock in `DeviceQueue::lock` to `Adapter::device_from_raw` (commit 32), which
  wgpu-hal then always takes, or takes wgpu-hal's through `as_hal` (`Queue::lock_queue`, `Queue::queue_lock`,
  also on `Device`; commit 30). The lock is a `lock(scope)`/`unlock(scope)` pair, scoped to one queue or every
  queue, so that FFmpeg's `lock_queue`/`unlock_queue` callbacks can implement or call it. Several wgpu-hal
  devices made from one `VkDevice` must be given one lock. A second wgpu-core device on the same raw queue is
  foreign work to the first: give both the same lock.
- A queue created with `VK_DEVICE_QUEUE_CREATE_INTERNALLY_SYNCHRONIZED_BIT_KHR` takes no lock unless given one
  (commit 31).
- Swapchain teardown waits for its presents only: on their fences, without the lock, where the device has
  `swapchainMaintenance1` (commit 33), else for wgpu's queue to become idle, under the lock (commit 29). It
  never waits for the device, so the device's other queues need no lock against wgpu.
- A holder of the lock must not call into wgpu, wgpu-hal, or stage a semaphore, nor may a logger or debug
  messenger that runs inside a Vulkan call take it. Debug builds check it for locks taken through wgpu-hal; the
  wgpu-core half of the check needs lock validation (`--cfg wgpu_validate_locks_debug`). `vkQueuePresentKHR`
  can block in the driver while wgpu-hal holds the lock.
- Not covered: `vkDestroyDevice` requires every queue of the device to be unused, which no lock can provide.
  Without present fences, a foreign batch on the shared queue that waits on a semaphore that only a later
  submission to the same queue signals keeps the teardown's idle wait, which holds the lock, from ending.
- From libavutil 62 on, FFmpeg has no lock callbacks: a queue it shares with wgpu must then be internally
  synchronized (on every queue of the device that FFmpeg uses), or FFmpeg must have a queue of its own.
- **One lock per topology** (the owner's decision 2 of the third fix round): wgpu-interop stops staging
  semaphores into wgpu's batches and submits raw wait-only and signal-only batches around `wgpu::Queue::submit`
  under the queue lock (third review item 9). wgpu's semaphore staging is unchanged. The consumers' changes are
  written out in the lane's report, not applied.

DX12's `ID3D12CommandQueue` and Metal's `MTLCommandQueue` need no lock: both APIs serialize submissions
themselves. GLES already exposes its context lock (`AdapterContext::lock`).

Upstream: no issue, PR or accepted design adds a queue lock (searched 2026-11-11) or present fences
(searched 2026-11-12). #10675's "Not in this PR" names the `vkDeviceWaitIdle` gap, without a maintainer reply. The
precedents are ANGLE's `eglLockVulkanQueueANGLE`, libplacebo's `lock_queue`, vkd3d's `vkd3d_acquire_vk_queue` and
DXVK's `LockSubmissionQueue`; for present fences, libplacebo and ANGLE.

## Upstream review points

- **Policy:** `AGENTS.md` forbids fully agentic PRs and agent co-authorship, and `CONTRIBUTING.md` asks
  contributors to write descriptions and large comment blocks themselves. The commits carry no
  `Co-Authored-By` trailers (removed on 2026-11-11, the owner's decision). Their messages and larger comment
  blocks are the owner's to rewrite before any PR.
- **GL texture units (commit 3):** per pass kind, not per pipeline as Dawn does. Dawn applies bind groups at
  each draw for the current pipeline; wgpu-core sets a bind group again only when its layout changes, so
  per-pipeline units would mean deferring all binding and rebinding on every pipeline switch. Per pass kind
  keeps binding in `set_bind_group` and fits the 32 units GLES guarantees.
- **The noop device type (commit 8):** `None` reports `Cpu`, as the code always did; the documentation said
  `Other`, which would rank an enabled noop adapter above software adapters under a power preference and
  exclude it from `force_fallback_adapter`. An owner decision; upstream may prefer the documented default.
- **Callback delivery (commits 14 and 16):** an implicit `ProcessEvents` at the end of each delivering call,
  per instance, as webgpu.h's instance-level `ProcessEvents` and Dawn's `EventManager` are. wgpu-core's
  `Device::get_queue` is no longer public.
- **The noop backend** guards its state with a spin lock: without `std`, `wgpu_sync::Mutex` is not `Sync`.
  Its module keeps `#![allow(unused_variables)]` from `trunk`.
- **lock_api 0.5** (gfx-rs/wgpu#10894 widened wgpu to `lock_api >=0.4.6, <0.6.0`): commit 30's own lock keeps no
  guard state, and its file compiles and passes its unit tests against lock_api 0.5.0 and parking_lot 0.13.0 in a
  scratch crate. The branch's `Cargo.lock` stays on lock_api 0.4.14.
- **gfx-rs/wgpu#10304** reworks the `open_with_callback`/`CreateDeviceCallback` code that commit 31 edits;
  it is not in the base. gfx-rs/wgpu#10895 and #8388, upstream since 2026-11-11, are: 14 gives wgpu-core's
  `Device::queue` for #10895's `wgpu::Device::queue`, and 29 and 30 make #8388's DXGI-swapchain teardown wait
  for the device's queue under the queue lock.
- **Validation layers older than Vulkan 1.4.321** do not know `VK_KHR_swapchain_maintenance1` (promoted in
  1.4.321). They report `VUID-VkDeviceCreateInfo-pNext-pNext` at every device creation that enables it with its
  feature struct, whose structure type the KHR and EXT extensions share: they name the EXT extension as its only
  parent. Seen with SDK 1.4.304 (header 304) on the RTX 5090; the 1.4.341 layer on eddy2lnx accepts it. wgpu's tests
  fail on any validation message, so they need a layer of 1.4.321 or later wherever a driver lists the KHR extension.
- **CI's wasm32 row `clippy --tests --features glsl,spirv` failed on commit 16 before this rebase:** commit 16's
  test `concurrent_deliveries_call_every_callback_once` shares an instance's `PendingCallbacks` between threads,
  and `PendingCallbacks` is `Sync` only with `send_sync`, without which its queued callbacks need not be `Send`:
  four E0277 errors, one per kind of callback. 16 now builds the test only with `send_sync`: the rebase folded
  commit 40, which did, into it (the owner's decision 4 of review 4). The step's other five commands, three clippy
  and two `doc`, passed before it too.
- **The CHANGELOG** entries of commits 28 to 33 are cut to `trunk`'s length; 28 and 31 are `BREAKING:`, and 28
  is `fix(core)!:` (it tightens `unsafe` contracts).
- **`device_from_raw` takes `enabled_features`** (commit 43, `BREAKING:` in the CHANGELOG): every caller passes
  the features its device was created with. Upstream's #9980 asks for validated alternatives to the `_from_raw`
  APIs, and #10304 an extension API; neither covers a raw device's enabled features.
- **Per-device downlevel capabilities** (commit 51, `BREAKING:` in the CHANGELOG): `hal::Device` requires
  `downlevel_capabilities`, and `wgpu::custom::DeviceInterface` requires `downlevel_capabilities`. A HAL backend
  reports what its devices have; only Vulkan's can differ from the adapter's. `Adapter::missing_downlevel_features`
  is gone with the refusal.
- **`device_from_raw` refuses unsupported requested features** (commit 53, `BREAKING:`): a caller that passed its
  adapter's features for a device created elsewhere is refused, and requests a subset of
  `Adapter::device_features` instead. #9980's validated alternatives would carry this check.
- **`hal::Device::features`** (commit 56, `BREAKING:`): every hal backend reports the features a device was opened
  with, and `create_device_from_hal` refuses others with the new `RequestDeviceError::FeaturesNotOpened`.
- **A present scaling mode** (commit 73): `Auto` puts `VK_PRESENT_SCALING_STRETCH_BIT` on every Vulkan swapchain
  whose surface lists it, where the driver placed a frame of another size by itself before (NVIDIA: 1:1 at the
  top-left), so an application that asks nothing now stretches, as on DX12. With it NVIDIA no longer answers
  `Outdated` when the window has another size (the `scaling_modes` trial on the RTX 5090: "Success, then Success"
  with any scaling, "Success, then Outdated" without), as the specification allows: an application that
  reconfigures on `Outdated` alone reconfigures less often during a drag. On Metal `Auto` leaves the layer's
  `contentsGravity` as it is (79), also the gravity of an earlier configuration with an explicit mode. A
  configuration made as a struct literal needs the new field, a `hal::SurfaceCapabilities` literal
  `auto_keeps_placement` (79), `hal::Device` a new method, an exhaustive match on `hal::SurfaceError` a new variant,
  and a Vulkan caller of `set_next_swapchain_create_chain` keeps its chain valid past a configuration refused for what it
  asks, a scaling mode or a colour (85), which also keeps the configured swapchain (85).
- **The capabilities for a device** (commit 76): a `wgpu::custom` backend implements
  `SurfaceInterface::get_capabilities_for_device`.
- **A background colour** (commit 77): DX12 presents with `Present1` instead of `Present`, with parameters that update
  the whole frame and scroll nothing, as `Present` presents; a configuration made as a struct literal needs the new
  field. The colour shows only with `OneToOne`, so an application that sets one and stretches sees no change. DXGI gets
  the colour's sRGB-encoded components, as the composed SDR desktop showed (`#808080` given as linear components showed
  `#373737`); what an HDR or wide-colour desktop composes was not checked.
- **A refused device request's reason** (commit 81): `RequestDeviceError::as_core` is `cfg(wgpu_core)`, and
  `FailedLimit`'s accessors give `name` as `&str` (the field is a `Cow<'static, str>`).
- **The properties2 commands** (commit 82): wgpu's own instances now query through Vulkan 1.1's commands wherever
  the instance and the physical device are 1.1 or later, instead of the extension's, which `vk.xml` makes their
  aliases. `Instance::from_raw`'s safety contract: `instance_api_version` must be below 1.1 for an instance
  created for Vulkan 1.0, whatever the loader supports (a caller that passes `vkEnumerateInstanceVersion` for such
  an instance breaks it), and `extensions` need not hold `VK_KHR_get_physical_device_properties2`. A physical device
  without the commands no longer keeps `VK_EXT_memory_budget`.
- **A device's effective version** (commit 84, `BREAKING:`): `instance_api_version` is the instance's
  `apiVersion`, so `InstanceShared::instance_api_version` reads 1.3 on wgpu's own instance where it read the
  loader's version (1.4.363 here), and a `from_raw` caller passes the `apiVersion` it created the instance with:
  wgpu-interop, which passes the loader's version for a caller's instance, must pass the caller's. A physical
  device newer than its instance uses only its instance's version, and a device extension whose `vk.xml`
  dependencies fail is no longer enabled (82's two special cases are two of them now).
- **Limit bucketing** (commit 87): an adapter is bucketed before the instance adjusts it. Under strict
  compliance it gets the bucket it gets without, as WebGPU's; `AdapterLimitBucketInfo`'s raw limits are the
  backend's, where enumeration recorded the buffer limits clamped for indirect validation.
- **Subgroup sizes under strict compliance** (commit 93): every adapter reports 4 and 128 there today, since
  `SUBGROUP` is native-only in wgpu (its doc: "it has not yet been moved to `FeaturesWebGPU`"); once upstream moves
  it, an adapter with the feature keeps its own sizes, as the rule is written for the feature, not for the flag.
  `AdapterLimitBucketInfo`'s raw sizes stay the backend's.
- **A wrapped adapter's offer** (commit 71): `create_adapter_from_hal` now changes the limits, and under strict
  compliance the features, that a hal user's adapter reports, as enumeration changes an enumerated adapter's. A
  caller that relied on the driver's limits through a wrapped adapter sees enumeration's.
- **The subgroup rules** (commits 59 and 60) are in the derivation, not in Naga: upstream #8207 aligned Naga's
  capabilities with wgpu's features, and Dawn likewise offers no `subgroups` with `shader-f16` on a device without
  `shaderSubgroupExtendedTypes`.
- **Naga's capabilities** (commit 69) change `naga`'s output: a user that restricts `spv::Options::capabilities`
  must allow the indexing capabilities. Uniform buffer arrays written without theirs are a leniency the owner chose
  to keep (review 5), which upstream may not want.
- **The derivation's rules** (commits 45 to 50) are the specification's, cited in each commit. The two places
  where the owner decided on review 5: wgpu-hal's own devices enable `fullDrawIndexUint32` (decision 1), and a
  sliced 3D compression request enables its family's feature, as WebGPU's feature dependencies imply.

## Tests not run here

- **The window gate** (the owner's decision 3 of the third fix round) ran on 2026-11-12/13 with the owner:
  `tests/tests/wgpu_surface_operations.rs` (commits 26 and 27), `trunk`'s `tests/tests/wgpu_surface.rs`, a live
  resize of `wgpu-examples cube` on Vulkan, `configure_race` alone per adapter at the tip and at commit 27
  (`8a42f5dab`'s library), and commit 32's build (no present fences). The kit and its logs are in the lane's
  report. **The branch adds no failure on any platform.**
  - **Windows** (RTX 5090, AMD Radeon iGPU, WARP; DX12, Vulkan, GL): the five trials on every adapter,
    `wgpu_surface` at the tip, the base and commit 32, and `configure_race` alone on all six adapters at the tip
    and the base pass. The cube's live resize by hand: on the 5090 at the tip (present fences) and at commit 32,
    nothing unusual; on the AMD iGPU at the tip (the fallback), about one frame per second (Residual behaviour).
  - **eddy2lnx, Wayland** (GNOME, the display on NVIDIA): NVIDIA Vulkan passes everything (the five trials,
    `wgpu_surface`, `configure_race` at the tip and the base, commit 32's trials, four cube drags), its teardown
    on present fences. AMD fails at the base too: mutter cannot import RADV's dmabufs on the NVIDIA-driven
    display, and RADV reports no present support there. NVIDIA GL does not support the surface (environment).
  - **eddy2lnx, X11** (bare Xorg on display `:5`, VT4, openbox, no compositor; unattended, `xdotool` resizes):
    on NVIDIA and AMD (PRIME), the five trials and `configure_race` pass at the tip and the base, the cube
    survives every resize stream, and commit 32's trials pass; both teardowns on present fences.
  - **`trunk`'s `wgpu_surface` fails under X11 at the base as at the tip,** on both GPUs (NVIDIA: `Outdated`; AMD:
    `Suboptimal`). The test configures 256×256, then 512×512, on an invisible window that keeps winit's 800×600,
    and takes only `Success` from the first acquire; Mesa's X11 WSI marks such a swapchain `SUBOPTIMAL` at creation
    by design. This is `trunk`'s test, not the branch: noted here only (the owner, 2026-11-13).
- Review 5's paths that no device here has (rows 61 and 63 to 66): a portability implementation, a device older
  than Vulkan 1.3, one with mesh shaders but without `multiDrawIndirect`. Their rules have unit tests where a rule can
  be tested without a device. 68's device test runs on RADV only, the one driver here with `VK_EXT_headless_surface`.
  Naga's SPIR-V snapshots were regenerated with the `spirv-cross` of Vulkan SDK 1.4.363, where CI pins 1.4.357: one
  GLSL snapshot that 1.4.363 writes differently, and that the series does not change, was left as it was.
- Commit 7 (Vulkan discard) is tested only by commit 26's `discarded_images`.
- 94 has no test in wgpu's suites. Its state needs a panic that traps and an instance that runs on after it, which only a `wasm32-unknown-unknown` page has, and the wasm suite gives each test a page of its own and fails it on any panic. It was pinned by two `wasm-bindgen-test` rows in one Node instance on the noop backend (the first traps a panic; the second maps a buffer and polls), whose second row failed at 93 (the callback never called) and passes here.
- 95's EGL step-down needs a driver that grants exactly the version asked for: NVIDIA's (615.71.09, RTX 5060 Ti, eddy2lnx, Rust 1.96.1). A probe that requests a default device on every GL adapter, with glvnd's EGL vendor forced to NVIDIA, to Mesa, and left to choose (NVIDIA): at 93 NVIDIA gave a 3.3.0 context and `request_device` failed with "Parent device is lost" (the indirect-validation compute pipeline); here it gives 4.6.0 and a device. Mesa's radeonsi gave a device at both, with the same features and downlevel flags.
- 82's extension branch runs on every GPU here since 84, on instances created for Vulkan 1.0 with the extension
  (84's device tests), besides `properties2::source`'s table. Its DRM surface site and 84's cap there (Linux, a DRM
  display) are type-checked on eddy2lnx only. `VK_EXT_memory_budget`'s drop, which needs a physical device without
  the commands, is pinned by 84's dependency oracle on the CPU.
- 85's and 86's device pins run on RADV only (eddy2lnx), the one driver here with `VK_EXT_headless_surface`.
- 97's GPU test (`dx12_plane_textures`) ran without the D3D12 debug layer: no machine here has the Graphics Tools feature, so it checks each plane's contents, which were right before the fix too, on the RTX 5090, WARP, the Arc B570 and the Radeon iGPU. The subresources the barriers name are pinned by its unit tests. Under the debug layer (the Agility SDK that `cargo xtask test` installs ships one), the chroma wrapper's first write would name luma's subresource with a before-state that the luma write just changed in the same command list, an error there; not run.
- Commit 24 (Metal) and commit 21's `copy_external_image_to_texture` (WebGL) were type-checked with Rust 1.99.0
  for `aarch64-apple-ios` and `wasm32-unknown-unknown`; nothing ran on those platforms. So were 73's Metal mapping
  (`contentsGravity`, its refusal of `OneToOne`), 79's `Auto` that leaves the gravity alone (its wgpu-core half
  is pinned on the CPU), and 76's and 77's web backend, and the Metal backend also for
  `aarch64-apple-darwin` with the stable toolchain (1.100.0).
- 77's background colour was read back from DXGI (`GetBackgroundColor`) on every DX12 adapter here, and frames were
  presented with it. What the compositor shows was captured by the resize lane on an SDR desktop (the open list,
  closed), not on an HDR one.
- The Vulkan device tests (wgpu-hal's `vulkan::device_tests`, the `wgpu_vulkan` binary) open devices and skip at
  run time where there is no Vulkan; they run on CPU adapters too. The lane's CPU suites leave them out by name
  (`device_tests::`); the lane runs them under the GPU lock. wgpu-hal's need `VK_EXT_headless_surface` (Mesa has it,
  NVIDIA's and the Windows drivers do not), so headless, the present-fence path ran on RADV only; NVIDIA's ran in
  the window gate on eddy2lnx (Wayland and X11, above). The internally synchronized queue's tests need
  `VK_KHR_internally_synchronized_queues` (NVIDIA 615 on eddy2lnx has it, RADV there does not).
- The lazy adapter's device tests (commits 35, 38 and 39) expose the adapters of every native backend: only DX12's
  exposure creates a device, GL creates contexts, and Vulkan and Metal create none. They skip where there is no
  adapter of their kind, and `dx12::selects_in_dxgi_order` skips without DXGI 1.6. They ran under the GPU lock here
  (RTX 5090, AMD Radeon iGPU, WARP; DX12, Vulkan and GL), last in review 4's fix round, with the early stop and the
  DirectComposition surface variant: DX12 exposes DXGI's adapters only up to its selection, alone and for a
  surface, and none where a Vulkan adapter ranks first; the base fails the DX12 test. Before that round they ran
  on eddy2lnx too (Vulkan and GL on each GPU). Their skips were compiled, not run: every machine here has the
  adapters.
- wgpu-hal's DX12 code was checked with its MSRV, 1.87, for `x86_64-pc-windows-msvc` on eddy2lnx, as CI's Windows
  MSRV rows do, at each of commits 35 to 41. That compiles the libraries, not the tests.
- Option A's case, a per-app GPU preference that gives DX12's selection another device type, was not reproduced:
  it needs per-app graphics settings in the owner's registry, which the lane does not write.
- The wasm gpu tests, `web_request_adapter` among them (commit 37), ran in the fork's rig here, last in review 4's
  fix round (432/432): headless Chromium 149,
  whose `navigator.gpu` exists and whose `requestAdapter` resolves `null`, and WebGL on SwiftShader. The three tests
  that replace `requestAdapter` check that wgpu called the replacement, and fail when it is not installed.
- The caller-enabled features' device tests (commit 43, `vulkan::device_tests::enabled_features`) run on every
  Vulkan adapter. The teardown pin needs `VK_EXT_headless_surface`, so it ran on RADV only (eddy2lnx); on the other
  adapters the paths test checks that presents signal no fence. Commit 42's path, a device older than Vulkan 1.3,
  exists on no machine here: its test is the extension list.
- The per-device downlevel round's device tests (commits 51 to 53: four in `vulkan::device_tests::enabled_features`,
  three in `wgpu_vulkan`'s `device_tests::downlevel`) ran on every Vulkan adapter here and on eddy2lnx, the two that
  watch the validation layer under it (it needs `InstanceFlags::DEBUG` as well as `VALIDATION`). The older-device
  paths of commits 46 and 49 exist on no machine here: their tests are synthetic devices of Vulkan 1.0 to 1.3.
  Each commit's `wgpu-info` from 45 to 53 reports the same features and downlevel flags as 44's on every adapter
  here (Vulkan, DX12 and GL), and eddy2lnx's two Vulkan adapters report at 53 what they did in the lazy adapter
  round: 45 changes no offer, and those that 47 and 50 can narrow narrow on no adapter here.
- The rebase onto `60cef2be8` ran at its tip: the CPU suites here and on eddy2lnx; the GPU set (wgpu-gpu,
  wgpu-examples, the player's and wgpu-benchmark's tests, the Vulkan device tests) on the RTX 5090 (Vulkan, DX12
  and GL) and WARP here, and on eddy2lnx's RTX 5060 Ti and RADV; here the six surface trials and `wgpu_surface`,
  with 73's leg for the DXGI swapchain of the Vulkan backend on a device created without
  `swapchainMaintenance1`. Each test that fails at the tip fails the same way at the base, on the same adapter.
  That run built here without `static-dxc`, whose static library links Visual Studio's ATL, which this machine
  lacked then: its Windows runs took DXC from the Vulkan SDK's `dxcompiler.dll` (`WGPU_DX12_COMPILER=dxc`).
- Commits 103 to 110 ran at their tip, each test once (the owner's rule of 2026-11-27: a test that passed on one machine
  is done): here the CPU suite; every Vulkan device test, wgpu-gpu's DX12 plane tests and the surface trials on the
  RTX 5090 and WARP; then, with the workspace's own feature set, `static-dxc` included (ATL now installed), the build,
  CI's Windows and Android clippy rows and the rest of the GPU set. On eddy2lnx the Vulkan device tests that need
  `VK_EXT_headless_surface`, which no Windows driver here offers, on RADV. Each test that fails at the tip fails the
  same way at the base.
