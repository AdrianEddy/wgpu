//! `Device::create_render_pipeline_async` and `create_compute_pipeline_async`: the pipeline a
//! creation resolves to draws and dispatches as one created at once, and the error a creation
//! meets is the future's, reported neither to an error scope nor to the uncaptured error handler.

use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

use wgpu_test::{
    apply, gpu_test, GpuTestConfiguration, GpuTestInitializer, TestParameters, TestingContext,
};

pub fn all_tests(vec: &mut Vec<GpuTestInitializer>) {
    vec.extend([
        RENDER_PIPELINE_ASYNC_DRAWS,
        COMPUTE_PIPELINE_ASYNC_DISPATCHES,
        PIPELINE_ASYNC_ERRORS_ARE_THE_FUTURES,
    ]);
}

/// A triangle over the whole target, magenta.
const DRAW: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 1.0, 1.0); }
";

static TARGETS: [Option<wgpu::ColorTargetState>; 1] = [Some(wgpu::ColorTargetState {
    format: wgpu::TextureFormat::Rgba8Unorm,
    blend: None,
    write_mask: wgpu::ColorWrites::ALL,
})];

/// Writes 42 to the first element of its storage buffer.
const DISPATCH: &str = "
@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(1) fn cs() { out[0] = 42u; }
";

fn render_descriptor<'a>(
    module: &'a wgpu::ShaderModule,
    vertex: &'a str,
) -> wgpu::RenderPipelineDescriptor<'a> {
    wgpu::RenderPipelineDescriptor {
        label: Some("async render pipeline"),
        layout: None,
        vertex: wgpu::VertexState {
            module,
            entry_point: Some(vertex),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState::default(),
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &TARGETS,
        }),
        multiview_mask: None,
        cache: None,
    }
}

fn compute_descriptor<'a>(
    module: &'a wgpu::ShaderModule,
    entry: &'a str,
) -> wgpu::ComputePipelineDescriptor<'a> {
    wgpu::ComputePipelineDescriptor {
        label: Some("async compute pipeline"),
        layout: None,
        module,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    }
}

#[apply(gpu_test!)]
static RENDER_PIPELINE_ASYNC_DRAWS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(TestParameters::default())
    .run_async(render_pipeline_async_draws);

async fn render_pipeline_async_draws(ctx: TestingContext) {
    let module = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("draw"),
            source: wgpu::ShaderSource::Wgsl(DRAW.into()),
        });
    let pipeline = ctx
        .device
        .create_render_pipeline_async(&render_descriptor(&module, "vs"))
        .await
        .expect("a valid pipeline resolves");

    let size = wgpu::Extent3d {
        width: 4,
        height: 4,
        depth_or_array_layers: 1,
    };
    let target = ctx.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("target"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let readback = ctx.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = ctx
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.draw(0..3, 0..1);
    }
    encoder.copy_texture_to_buffer(
        target.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT),
                rows_per_image: None,
            },
        },
        size,
    );
    ctx.queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();
    let data = readback.slice(..).get_mapped_range().unwrap();
    assert_eq!(&data[..4], &[255, 0, 255, 255], "the pipeline drew");
}

#[apply(gpu_test!)]
static COMPUTE_PIPELINE_ASYNC_DISPATCHES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(TestParameters::default().test_features_limits())
    .run_async(compute_pipeline_async_dispatches);

async fn compute_pipeline_async_dispatches(ctx: TestingContext) {
    let module = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("dispatch"),
            source: wgpu::ShaderSource::Wgsl(DISPATCH.into()),
        });
    let pipeline = ctx
        .device
        .create_compute_pipeline_async(&compute_descriptor(&module, "cs"))
        .await
        .expect("a valid pipeline resolves");

    let storage = ctx.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("storage"),
        size: 4,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        mapped_at_creation: false,
    });
    let readback = ctx.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let bind_group = ctx.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: storage.as_entire_binding(),
        }],
    });
    let mut encoder = ctx
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&storage, 0, &readback, 0, 4);
    ctx.queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();
    let data = readback.slice(..).get_mapped_range().unwrap();
    assert_eq!(
        bytemuck::cast_slice::<u8, u32>(&data),
        [42],
        "the pipeline dispatched"
    );
}

#[apply(gpu_test!)]
static PIPELINE_ASYNC_ERRORS_ARE_THE_FUTURES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(TestParameters::default().test_features_limits())
    .run_async(pipeline_async_errors_are_the_futures);

async fn pipeline_async_errors_are_the_futures(ctx: TestingContext) {
    let draw = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("draw"),
            source: wgpu::ShaderSource::Wgsl(DRAW.into()),
        });
    let dispatch = ctx
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("dispatch"),
            source: wgpu::ShaderSource::Wgsl(DISPATCH.into()),
        });
    let uncaptured = Arc::new(AtomicUsize::new(0));
    let count = uncaptured.clone();
    ctx.device.on_uncaptured_error(Arc::new(move |_| {
        count.fetch_add(1, Ordering::Relaxed);
    }));

    // The creations start inside a scope, and resolve outside it, so that an error reported to the
    // device on either side is seen: by the scope at the call, by the handler while they resolve.
    let scope = ctx.device.push_error_scope(wgpu::ErrorFilter::Validation);
    let render = ctx
        .device
        .create_render_pipeline_async(&render_descriptor(&draw, "no_such_entry"));
    let compute = ctx
        .device
        .create_compute_pipeline_async(&compute_descriptor(&dispatch, "no_such_entry"));
    let scoped = scope.pop().await;
    let (render, compute) = (render.await, compute.await);
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();

    assert!(
        scoped.is_none(),
        "a creation reported its error to a scope: {scoped:?}"
    );
    assert_eq!(
        uncaptured.load(Ordering::Relaxed),
        0,
        "a creation reported its error to the device"
    );
    assert!(
        matches!(render, Err(wgpu::Error::Validation { .. })),
        "{render:?}"
    );
    assert!(
        matches!(compute, Err(wgpu::Error::Validation { .. })),
        "{compute:?}"
    );
}
