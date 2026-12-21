use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ClipperRegistry")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ClipperRegistry", feature = "UnityEngine+UI+ClipperRegistry")]
    class ClipperRegistry: __il::Il2CppObject {
        fields {
            pub m_Clippers: __il::Gc<crate::UnityEngine::UI::Collections::IndexedSet_1<__il::Gc<crate::UnityEngine::UI::IClipper>>>,
        }
        methods {
            inst fn Cull();
            static fn Disable(c: __il::Gc<crate::UnityEngine::UI::IClipper>);
            ctor fn New();
            static fn Register(c: __il::Gc<crate::UnityEngine::UI::IClipper>);
            static fn Unregister(c: __il::Gc<crate::UnityEngine::UI::IClipper>);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::UI::ClipperRegistry>;
        }
    }
}
