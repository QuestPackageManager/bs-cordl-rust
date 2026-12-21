use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+Input+NativeUpdateCallback")]
cordl_type! {
    #[il2cpp("UnityEngineInternal.Input", "NativeUpdateCallback", feature = "UnityEngineInternal+Input+NativeUpdateCallback")]
    class NativeUpdateCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(updateType: crate::UnityEngineInternal::Input::NativeInputUpdateType, buffer: __il::Gc<__il::Il2CppObject>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
