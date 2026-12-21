use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+StyleRule")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "StyleRule", feature = "UnityEngine+UIElements+StyleRule")]
    class StyleRule: __il::Il2CppObject {
        fields {
            pub m_Properties: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleProperty>>>,
            pub line: i32,
            pub customPropertiesCount: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_properties() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::UIElements::StyleProperty>>>;
        }
    }
}
