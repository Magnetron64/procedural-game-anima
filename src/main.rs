use std::error::Error;

use cgmath::*;
use gpu_data::{GpuData, Indices, index_upload, upload_to_storage};
use model_handler::{GpuModel, Model};
use player::Constants;
use player::{Camera, Player};
use sdl3::event::*;
use sdl3::gpu::*;
use sdl3::keyboard::*;
use sdl3::pixels::*;
use shaders::get_fs;
use shaders::get_vs;
use std::time::*;
use terrain::Terrain;
mod gpu_data;
mod model_handler;
mod player;
mod shaders;
mod terrain;

fn main() -> Result<(), Box<dyn Error>> {
    let sdl = sdl3::init()?;
    let frame_rate = 165;
    let mut now = Instant::now();
    let video = sdl.video()?;

    let mouse_subsystem = sdl.mouse();

    let (mut w, mut h) = (800, 600);
    let mut aspect = w as f32 / h as f32;
    let mut player = Player::new(
        Camera::new(Vector3::new(0.0, 0.0, 0.0), 0.01, aspect, 0.2, 0.1),
        0.5,
    );

    let mut window = video
        .window("anima", 800, 600)
        .vulkan()
        .fullscreen()
        .position_centered()
        .input_grabbed()
        .resizable()
        .build()?;

    let mut event_pump = sdl.event_pump()?;

    let mut device = sdl3::gpu::Device::new(ShaderFormat::SPIRV, false)?.with_window(&window)?;

    let vs = get_vs(&device);

    let fs = get_fs(&device);

    let swapchain_format = device.get_swapchain_texture_format(&window);

    let pipeline = device
        .create_graphics_pipeline()
        .with_fragment_shader(&fs)
        .with_vertex_shader(&vs)
        .with_primitive_type(sdl3::gpu::PrimitiveType::TriangleList)
        .with_fill_mode(sdl3::gpu::FillMode::Fill)
        .with_rasterizer_state(
            RasterizerState::default()
                .with_enable_depth_bias(false)
                .with_enable_depth_clip(true)
                .with_fill_mode(sdl3::gpu::FillMode::Fill)
                .with_cull_mode(CullMode::Back),
        )
        .with_depth_stencil_state(
            DepthStencilState::default()
                .with_enable_depth_test(true)
                .with_enable_depth_write(true)
                .with_compare_op(sdl3::gpu::CompareOp::Less),
        )
        .with_target_info(
            GraphicsPipelineTargetInfo::new()
                .with_color_target_descriptions(&[ColorTargetDescription::new()
                    .with_format(swapchain_format)
                    .with_blend_state(
                        ColorTargetBlendState::default()
                            .with_src_color_blendfactor(BlendFactor::One)
                            .with_dst_color_blendfactor(BlendFactor::Zero)
                            .with_color_blend_op(BlendOp::Add)
                            .with_src_alpha_blendfactor(BlendFactor::One)
                            .with_dst_alpha_blendfactor(BlendFactor::Zero)
                            .with_alpha_blend_op(BlendOp::Add)
                            .with_enable_blend(true),
                    )])
                .with_has_depth_stencil_target(true)
                .with_depth_stencil_format(sdl3::gpu::TextureFormat::D32Float),
        )
        .build()?;

    let mut depth_texture = device.create_texture(
        TextureCreateInfo::default()
            .with_type(sdl3::gpu::TextureType::_2D)
            .with_format(sdl3::gpu::TextureFormat::D32Float)
            .with_width(w)
            .with_height(h)
            .with_num_levels(1)
            .with_layer_count_or_depth(1)
            .with_usage(sdl3::gpu::TextureUsage::DEPTH_STENCIL_TARGET)
            .with_sample_count(sdl3::gpu::SampleCount::NoMultiSampling),
    )?;

    let mut gpu_models = vec![];

    // let model = Model::new(
    //     Vector3::zero(),
    //     1.0,
    //     Quaternion::zero(),
    //     "/home/jonelis/output_file.json".to_string(),
    // );

    // let index_count = model.indices.len();
    // let mut vertex_buffer =
    //     upload_to_storage(&mut device, GpuData::new(model.vert_map[0].1.clone()))?;
    // let index_storage = index_upload(&mut device, Indices::new(model.indices.clone()))?;

    let mut terrain = Terrain::new();
    terrain.generate();
    let chunks = terrain.chunks;

    for chunk in chunks {
        let index_count = chunk.indices.len();

        // println!("{:?}", index_count);

        let index_buffer = index_upload(&mut device, Indices::new(chunk.indices.clone()))?;
        let mut vertex_buffer = upload_to_storage(
            &mut device,
            GpuData::new(
                chunk
                    .vertices
                    .iter()
                    .filter(|v| v.pos.is_some())
                    .map(|v| v.pos.unwrap())
                    .collect::<Vec<[f32; 4]>>(),
            ),
        )?;

        gpu_models.push(GpuModel::new(vertex_buffer, index_buffer, index_count));
    }

    let mut frame = 0;

    'main: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => break 'main,
                Event::KeyDown {
                    keycode: Some(Keycode::W),
                    ..
                } => {
                    player.step_forward();
                }
                Event::KeyDown {
                    keycode: Some(Keycode::S),
                    ..
                } => {
                    player.step_backward();
                }
                Event::KeyDown {
                    keycode: Some(Keycode::A),
                    ..
                } => {
                    player.step_right();
                }
                Event::KeyDown {
                    keycode: Some(Keycode::D),
                    ..
                } => {
                    player.step_left();
                }
                Event::Window { win_event, .. } => match win_event {
                    WindowEvent::Resized(width, height) => {
                        w = width as u32;
                        h = height as u32;
                        aspect = w as f32 / h as f32;

                        player.cam.update_aspect(aspect);

                        depth_texture = device.create_texture(
                            TextureCreateInfo::default()
                                .with_type(sdl3::gpu::TextureType::_2D)
                                .with_format(TextureFormat::D32Float)
                                .with_width(w)
                                .with_height(h)
                                .with_num_levels(1)
                                .with_layer_count_or_depth(1)
                                .with_usage(sdl3::gpu::TextureUsage::DEPTH_STENCIL_TARGET)
                                .with_sample_count(sdl3::gpu::SampleCount::NoMultiSampling),
                        )?;
                    }
                    _ => {}
                },

                _ => {}
            }
        }

        let mouse = event_pump.relative_mouse_state();
        mouse_subsystem.warp_mouse_in_window(&window, w as f32 * 0.5, h as f32 * 0.5);
        mouse_subsystem.show_cursor(false);
        // animate(model, &mut device, &mut vertex_buffer, &now, &mut frame);
        player.cam.rotate(mouse.y(), mouse.x());
        player.cam.cview();
        player.update();

        let mut command_buffer = device.acquire_command_buffer()?;

        if let Ok(swapchain) = command_buffer.wait_and_acquire_swapchain_texture(&window) {
            let final_color_targets = [ColorTargetInfo::default()
                .with_texture(&swapchain)
                .with_load_op(sdl3::gpu::LoadOp::CLEAR)
                .with_store_op(sdl3::gpu::StoreOp::STORE)
                .with_clear_color(Color::RGB(10, 10, 20))];

            let depth_target = DepthStencilTargetInfo::default()
                .with_clear_depth(1.0)
                .with_texture(&mut depth_texture)
                .with_load_op(sdl3::gpu::LoadOp::CLEAR)
                .with_store_op(sdl3::gpu::StoreOp::STORE);

            let render_pass = device.begin_render_pass(
                &command_buffer,
                &final_color_targets,
                Some(&depth_target),
            )?;

            for gpu_model in &gpu_models {
                render_pass.bind_graphics_pipeline(&pipeline);
                render_pass.bind_vertex_storage_buffers(0, &[gpu_model.vertex_buffer.clone()]);

                render_pass.bind_index_buffer(
                    &BufferBinding::with_buffer(BufferBinding::new(), &gpu_model.index_buffer),
                    sdl3::gpu::IndexElementSize::_32BIT,
                );

                command_buffer.push_vertex_uniform_data(
                    0,
                    &[Constants::new(
                        player.cam.view,
                        player.cam.projection,
                        Matrix4::one().into(),
                        player.cam.pos,
                    )],
                );

                render_pass.draw_indexed_primitives(gpu_model.index_count as u32, 1, 0, 0, 0);
            }
            device.end_render_pass(render_pass);
            command_buffer.submit()?;
        } else {
            println!("failed");
            command_buffer.cancel();
        }
        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / frame_rate));
    }

    Ok(())
}

pub fn animate(
    model: &Model,
    device: &mut Device,
    vertex_buffer: &mut Buffer,
    now: &Instant,
    frame: &mut usize,
) {
    // println!(
    //     "op: {:?}",
    //     (now.elapsed().as_secs_f32() + 0.1).abs() % (model.vert_map[*frame].0 * 0.1 + 0.1)
    // );
    // println!("time_e: {:?}", (now.elapsed().as_secs_f32()).abs());

    // println!("{:?}", (model.vert_map[*frame].0 * 0.1));

    if (now.elapsed().as_secs_f32() + 0.01).abs() % (model.vert_map[*frame].0 * 0.5 + 0.01) <= 0.01
    {
        *frame += 1;

        if *frame > model.vert_map.len() - 1 {
            *frame = 0;
        }

        *vertex_buffer = upload_to_storage(device, GpuData::new(model.vert_map[*frame].1.clone()))
            .expect("failed to get buffer");
    }
}
