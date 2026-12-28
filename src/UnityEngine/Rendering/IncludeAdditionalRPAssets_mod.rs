use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IncludeAdditionalRPAssets")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IncludeAdditionalRPAssets", feature = "UnityEngine+Rendering+IncludeAdditionalRPAssets")]
    class IncludeAdditionalRPAssets: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_version: crate::UnityEngine::Rendering::IncludeAdditionalRPAssets_Version,
            pub m_IncludeReferencedInScenes: bool,
            pub m_IncludeAssetsByLabel: bool,
            pub m_LabelToInclude: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+IncludeAdditionalRPAssets+Version")]
            pub Version = crate::UnityEngine::Rendering::IncludeAdditionalRPAssets_Version;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
            inst fn get_includeAssetsByLabel() -> bool;
            inst fn get_includeReferencedInScenes() -> bool;
            inst fn get_labelToInclude() -> __il::Gc<__il::Il2CppString>;
            inst fn set_includeAssetsByLabel(value: bool);
            inst fn set_includeReferencedInScenes(value: bool);
            inst fn set_labelToInclude(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IncludeAdditionalRPAssets+Version")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IncludeAdditionalRPAssets/Version")]
    enum IncludeAdditionalRPAssets_Version: i32 {
        Initial = 0i32,
        Count = 1i32,
        ;
        Last = Initial,
    }
}
