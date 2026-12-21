use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+Documentation")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "Documentation", feature = "UnityEngine+Rendering+Universal+Documentation")]
    class Documentation: crate::UnityEngine::Rendering::DocumentationInfo {
        consts {
            packageName: &'static str = "com.unity.render-pipelines.universal";
        }
        methods {
            static fn GetPageLink(pageName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
