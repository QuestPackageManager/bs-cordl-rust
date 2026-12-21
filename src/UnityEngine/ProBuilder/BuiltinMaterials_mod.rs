use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+BuiltinMaterials")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "BuiltinMaterials", feature = "UnityEngine+ProBuilder+BuiltinMaterials")]
    class BuiltinMaterials: __il::Il2CppObject {
        consts {
            dotShader: &'static str = "Hidden/ProBuilder/VertexShader";
            faceShader: &'static str = "Hidden/ProBuilder/FaceHighlight";
            k_SelectionPickerShader: &'static str = "Hidden/ProBuilder/SelectionPickerURP";
            lineShader: &'static str = "Hidden/ProBuilder/LineBillboard";
            lineShaderMetal: &'static str = "Hidden/ProBuilder/LineBillboardMetal";
            pointShader: &'static str = "Hidden/ProBuilder/PointBillboard";
            wireShader: &'static str = "Hidden/ProBuilder/FaceHighlight";
        }
        methods {
            static fn GetDefaultMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetLegacyDiffuse() -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetPreviewMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn Init();
            static fn get_ShapePreviewMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_colliderMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_defaultMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_edgePickerMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_facePickerMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_geometryShadersSupported() -> bool;
            static fn get_selectionPickerShader() -> __il::Gc<crate::UnityEngine::Shader>;
            static fn get_triggerMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            static fn get_vertexPickerMaterial() -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
