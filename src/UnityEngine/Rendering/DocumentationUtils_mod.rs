use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DocumentationUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DocumentationUtils", feature = "UnityEngine+Rendering+DocumentationUtils")]
    class DocumentationUtils: __il::Il2CppObject {
        methods {
            static fn GetHelpURL<TEnum>(mask: TEnum) -> __il::Gc<__il::Il2CppString>;
            static fn TryGetHelpURL(_cordl_type: __il::Gc<crate::System::Type>, url: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
        }
    }
}
