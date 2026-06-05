mod dispatcher;
mod layer_def;

use std::sync::OnceLock;

use ash::vk;

use crate::{
    dispatcher::{Dispatcher, Source},
    layer_def::{VkLayerDeviceCreateInfo, VkLayerInstanceCreateInfo},
};

// WTF - Wrap Transmute Function
macro_rules! wtf {
    ($func:ident, $param1:expr, $param2:expr, $typ:ty, $err:expr) => {
        unsafe {
            match $func($param1, $param2) {
                Some(out) => std::mem::transmute::<_, $typ>(out),
                None => return $err,
            }
        }
    };
}

static INSTANCE: OnceLock<vk::Instance> = OnceLock::new();

#[unsafe(no_mangle)]
extern "C" fn rblx_layer_vk_create_instance(
    p_create_info: *const vk::InstanceCreateInfo,
    p_allocator: *const vk::AllocationCallbacks,
    p_instance: *mut vk::Instance,
) -> vk::Result {
    let layer_instance_create_info =
        unsafe { (*p_create_info).p_next as *mut VkLayerInstanceCreateInfo };

    let p_layer_info = unsafe { (*layer_instance_create_info).u.p_layer_info };

    let next_gipa = unsafe { (*p_layer_info).pfn_next_get_instance_proc_addr };

    let next_create_instance = wtf!(
        next_gipa,
        vk::Instance::null(),
        c"vkCreateInstance".as_ptr(),
        vk::PFN_vkCreateInstance,
        vk::Result::ERROR_INITIALIZATION_FAILED
    );

    unsafe { (*layer_instance_create_info).u.p_layer_info = (*p_layer_info).p_next };

    let result = unsafe { next_create_instance(p_create_info, p_allocator, p_instance) };

    if result != vk::Result::SUCCESS {
        return result;
    }

    INSTANCE.get_or_init(|| unsafe { *p_instance });

    vk::Result::SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn rblx_layer_vk_create_device(
    p_physical_device: vk::PhysicalDevice,
    p_create_info: *const vk::DeviceCreateInfo,
    p_allocator: *const vk::AllocationCallbacks,
    p_device: *mut vk::Device,
) -> vk::Result {
    let layer_device_create_info =
        unsafe { (*p_create_info).p_next as *mut VkLayerDeviceCreateInfo };

    let p_layer_info = unsafe { (*layer_device_create_info).u.p_layer_info };

    let next_gipa = unsafe { (*p_layer_info).pfn_next_get_instance_proc_addr };
    let next_gdpa = unsafe { (*p_layer_info).pfn_next_get_device_proc_addr };

    let next_create_device = wtf!(
        next_gipa,
        *INSTANCE.get().unwrap(),
        c"vkCreateDevice".as_ptr(),
        vk::PFN_vkCreateDevice,
        vk::Result::ERROR_INITIALIZATION_FAILED
    );

    unsafe { (*layer_device_create_info).u.p_layer_info = (*p_layer_info).p_next };

    let result =
        unsafe { next_create_device(p_physical_device, p_create_info, p_allocator, p_device) };

    if result != vk::Result::SUCCESS {
        return result;
    }

    let next_qpkhr = wtf!(
        next_gdpa,
        *p_device,
        c"vkQueuePresentKHR".as_ptr(),
        vk::PFN_vkQueuePresentKHR,
        vk::Result::ERROR_INITIALIZATION_FAILED
    );

    let mut dispatcher = Dispatcher::default();

    register!(
        dispatcher,
        Source::GDPA(next_gdpa, unsafe { *p_device }),
        vkQueuePresentKHR
    );

    vk::Result::SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn rblx_layer_vk_get_device_proc_addr(
    device: vk::Device,
    p_name: *const std::ffi::c_char,
) -> vk::PFN_vkVoidFunction {
    todo!()
}
