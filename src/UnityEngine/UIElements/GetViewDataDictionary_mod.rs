use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GetViewDataDictionary")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GetViewDataDictionary", feature = "UnityEngine+UIElements+GetViewDataDictionary")]
    class GetViewDataDictionary: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke() -> __il::Gc<crate::UnityEngine::UIElements::ISerializableJsonDictionary>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
