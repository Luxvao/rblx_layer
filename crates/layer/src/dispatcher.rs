use std::{any::TypeId, collections::HashMap, ffi::CString, mem::transmute_copy};

use ash::vk;

#[macro_export]
macro_rules! register {
    ($dispatcher:expr, $src:expr, $fun:ident) => {
        paste::paste! {
            $dispatcher.resolve_insert::<ash::vk::[<PFN_ $fun>]>($src, stringify!($fun));
        };
    };
}

#[derive(Debug)]
pub enum Source {
    GIPA(vk::PFN_vkGetInstanceProcAddr, vk::Instance),
    GDPA(vk::PFN_vkGetDeviceProcAddr, vk::Device),
}

#[derive(Default, Debug)]
pub struct Dispatcher(HashMap<TypeId, vk::PFN_vkVoidFunction>);

impl Dispatcher {
    pub fn resolve_insert<T: 'static>(&mut self, src: Source, func: &str) -> Result<(), ()> {
        let func = match src {
            Source::GIPA(gipa, instance) => unsafe {
                gipa(instance, CString::new(func).map_err(|_| ())?.as_ptr())
            },
            Source::GDPA(gdpa, device) => unsafe {
                gdpa(device, CString::new(func).map_err(|_| ())?.as_ptr())
            },
        };

        if let None = func {
            return Err(());
        }

        self.0.insert(TypeId::of::<T>(), func);

        Ok(())
    }

    pub fn dispatch<T: 'static>(&mut self) -> Option<T> {
        self.0
            .get(&TypeId::of::<T>())
            .map(|i| unsafe { transmute_copy::<vk::PFN_vkVoidFunction, T>(i) })
    }
}
