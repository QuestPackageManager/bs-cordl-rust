use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+LoadResourceFunction")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "LoadResourceFunction", feature = "UnityEngine+UIElements+LoadResourceFunction")]
    class LoadResourceFunction: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(pathName: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>, dpiScaling: f32) -> __il::Gc<crate::UnityEngine::Object>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
