use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceRequest")]
cordl_type! {
    #[il2cpp("UnityEngine", "ResourceRequest", feature = "UnityEngine+ResourceRequest")]
    class ResourceRequest: crate::UnityEngine::AsyncOperation {
        fields {
            pub m_Path: __il::Gc<__il::Il2CppString>,
            pub m_Type: __il::Gc<crate::System::Type>,
        }
        methods {
            virtual(4) fn GetResult() -> __il::Gc<crate::UnityEngine::Object>;
            ctor fn New(ptr: crate::System::IntPtr);
            inst fn _ctor(ptr: crate::System::IntPtr) = ".ctor";
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::Object>;
        }
    }
}
