use ash::vk;

pub type PfnGetPhysicalDeviceProcAddr =
    Option<extern "C" fn(vk::Instance, *const std::ffi::c_char) -> vk::PFN_vkVoidFunction>;

pub type PfnVkSetInstanceLoaderData =
    Option<extern "C" fn(vk::Instance, *mut std::ffi::c_void) -> vk::Result>;

pub type PfnVkLayerCreateDevice = Option<
    extern "C" fn(
        vk::Instance,
        vk::PhysicalDevice,
        *const vk::DeviceCreateInfo,
        *const vk::AllocationCallbacks,
        *mut vk::Device,
        vk::PFN_vkGetInstanceProcAddr,
        vk::PFN_vkGetDeviceProcAddr,
    ) -> vk::Result,
>;

pub type PfnVkLayerDestroyDevice = Option<
    extern "C" fn(
        vk::Device,
        *const vk::AllocationCallbacks,
        vk::PFN_vkDestroyDevice,
    ) -> vk::Result,
>;

pub type PfnVkSetDeviceLoaderData =
    Option<extern "C" fn(vk::Device, *mut std::ffi::c_void) -> vk::Result>;

#[repr(C)]
pub enum VkLayerFunction {
    VkLayerLinkInfo = 0,
    VkLoaderDataCallback = 1,
    VkLoaderLayerCreateDeviceCallback = 2,
    VkLoaderFeatures = 3,
}

#[repr(C)]
pub struct VkLayerInstanceCreateInfo {
    pub s_type: vk::StructureType,
    pub p_next: *const std::ffi::c_void,
    pub function: VkLayerFunction,
    pub u: VkLayerInstanceCreateInfoU,
}

#[repr(C)]
pub union VkLayerInstanceCreateInfoU {
    pub p_layer_info: *mut VkLayerInstanceLink,
    pub pfn_set_instance_loader_data: PfnVkSetInstanceLoaderData,
    pub layer_device: LayerDevice,
    pub loader_features: vk::Flags,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerDevice {
    pfn_layer_create_device: PfnVkLayerCreateDevice,
    pfn_layer_destroy_device: PfnVkLayerDestroyDevice,
}

#[repr(C)]
pub struct VkLayerInstanceLink {
    pub p_next: *mut VkLayerInstanceLink,
    pub pfn_next_get_instance_proc_addr: vk::PFN_vkGetInstanceProcAddr,
    pub pfn_next_get_physical_device_proc_addr: PfnGetPhysicalDeviceProcAddr,
}

#[repr(C)]
pub struct VkLayerDeviceCreateInfo {
    pub s_type: vk::StructureType,
    pub p_next: *const std::ffi::c_void,
    pub function: VkLayerFunction,
    pub u: VkLayerDeviceCreateInfoU,
}

#[repr(C)]
pub union VkLayerDeviceCreateInfoU {
    pub p_layer_info: *mut VkLayerDeviceLink,
    pub pfn_vk_set_device_loader_data: PfnVkSetDeviceLoaderData,
}

#[repr(C)]
pub struct VkLayerDeviceLink {
    pub p_next: *mut VkLayerDeviceLink,
    pub pfn_next_get_instance_proc_addr: vk::PFN_vkGetInstanceProcAddr,
    pub pfn_next_get_device_proc_addr: vk::PFN_vkGetDeviceProcAddr,
}
