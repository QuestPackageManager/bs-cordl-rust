use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+SupportedOnRenderPipelineAttribute")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SupportedOnRenderPipelineAttribute", feature = "UnityEngine+Rendering+SupportedOnRenderPipelineAttribute")]
    class SupportedOnRenderPipelineAttribute: crate::System::Attribute {
        fields {
            pub _renderPipelineTypes_k__BackingField: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+SupportedOnRenderPipelineAttribute+SupportedMode")]
            pub SupportedMode = crate::UnityEngine::Rendering::SupportedOnRenderPipelineAttribute_SupportedMode;
        }
        methods {
            static fn GetSupportedMode_Il2CppArray_Type1(renderPipelineTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, renderPipelineAssetType: __il::Gc<crate::System::Type>) -> crate::UnityEngine::Rendering::SupportedOnRenderPipelineAttribute_SupportedMode = "GetSupportedMode";
            inst fn GetSupportedMode_Type0(renderPipelineAssetType: __il::Gc<crate::System::Type>) -> crate::UnityEngine::Rendering::SupportedOnRenderPipelineAttribute_SupportedMode = "GetSupportedMode";
            static fn IsTypeSupportedOnRenderPipeline(_cordl_type: __il::Gc<crate::System::Type>, renderPipelineAssetType: __il::Gc<crate::System::Type>) -> bool;
            ctor fn New_Il2CppArray1(renderPipeline: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>);
            ctor fn New_Type0(renderPipeline: __il::Gc<crate::System::Type>);
            inst fn _ctor_Il2CppArray1(renderPipeline: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) = ".ctor";
            inst fn _ctor_Type0(renderPipeline: __il::Gc<crate::System::Type>) = ".ctor";
            inst fn get_renderPipelineTypes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+SupportedOnRenderPipelineAttribute+SupportedMode"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "SupportedOnRenderPipelineAttribute/SupportedMode")]
    enum SupportedOnRenderPipelineAttribute_SupportedMode: i32 {
        Supported = 1i32,
        SupportedByBaseClass = 2i32,
        Unsupported = 0i32,
    }
}
