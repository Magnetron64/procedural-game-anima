use std::error::Error;
use std::fmt::Debug;

use sdl3::gpu::*;

const SIZE: usize = 131072;
const INDEX_SIZE: usize = 131072 * 5;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct GpuData<T: Copy + Default> {
    size: u32,
    padding: [u32; 3],
    array: [T; SIZE],
}

impl<T: Copy + Default> GpuData<T> {
    pub fn new(list: Vec<T>) -> Self {
        let mut end_list = [T::default(); SIZE];
        for (i, pos) in list.iter().enumerate() {
            end_list[i] = *pos;
        }
        Self {
            size: list.len() as u32,
            padding: [0; 3],
            array: end_list,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Indices {
    array: [u32; INDEX_SIZE],
}

impl Indices {
    pub fn new(list: Vec<u32>) -> Self {
        let mut end_list = [0u32; INDEX_SIZE];
        for (i, ind) in list.iter().enumerate() {
            end_list[i] = *ind;
        }

        Self { array: end_list }
    }
}

pub fn upload_to_storage<T: Clone + Copy + Debug>(
    device: &mut Device,
    data: T,
) -> Result<sdl3::gpu::Buffer, Box<dyn Error>> {
    let size = std::mem::size_of_val(&data);
    let transfer = device // takes 1ms
        .create_transfer_buffer()
        .with_usage(sdl3::gpu::TransferBufferUsage::UPLOAD)
        .with_size(size as u32)
        .build()?;

    let buffer = device
        .create_buffer()
        .with_usage(sdl3::gpu::BufferUsageFlags::GRAPHICS_STORAGE_READ)
        .with_size(size as u32)
        .build()?;

    let command_buffer = device.acquire_command_buffer()?;

    let mut mapped = transfer.map::<T>(device, true);
    mapped.mem_mut().copy_from_slice(&[data]);
    mapped.unmap();

    let pass = device.begin_copy_pass(&command_buffer)?;
    pass.upload_to_gpu_buffer(
        TransferBufferLocation::default()
            .with_transfer_buffer(&transfer)
            .with_offset(0),
        BufferRegion::default()
            .with_buffer(&buffer)
            .with_size(size as u32)
            .with_offset(0),
        true,
    );
    device.end_copy_pass(pass);
    command_buffer.submit()?;

    Ok(buffer)
}

pub fn index_upload<T: Clone + Copy + Debug>(
    device: &mut Device,
    data: T,
) -> Result<sdl3::gpu::Buffer, Box<dyn Error>> {
    let command_buffer = device.acquire_command_buffer()?;

    let size = std::mem::size_of_val(&data);
    let buffer = device
        .create_buffer()
        .with_usage(sdl3::gpu::BufferUsageFlags::INDEX)
        .with_size(size as u32)
        .build()?;
    let transfer = device
        .create_transfer_buffer()
        .with_usage(sdl3::gpu::TransferBufferUsage::UPLOAD)
        .with_size(size as u32)
        .build()?;
    let mut mapped = transfer.map::<T>(device, true);

    mapped.mem_mut().copy_from_slice(&[data]);

    mapped.unmap();

    let pass = device.begin_copy_pass(&command_buffer)?;
    pass.upload_to_gpu_buffer(
        TransferBufferLocation::default()
            .with_transfer_buffer(&transfer)
            .with_offset(0),
        BufferRegion::default()
            .with_buffer(&buffer)
            .with_size(size as u32)
            .with_offset(0),
        true,
    );
    device.end_copy_pass(pass);
    command_buffer.submit()?;

    Ok(buffer)
}
