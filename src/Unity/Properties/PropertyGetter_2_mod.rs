use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyGetter_2")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyGetter`2", feature = "Unity+Properties+PropertyGetter_2")]
    class PropertyGetter_2<TContainer, TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(container: __il::ByRefMut<TContainer>) -> TValue;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
