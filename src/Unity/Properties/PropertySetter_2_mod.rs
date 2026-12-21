use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertySetter_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertySetter`2", feature = "Unity+Properties+PropertySetter_2")]
    class PropertySetter_2<TContainer, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(container: __il::ByRefMut<TContainer>, value: TValue);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
