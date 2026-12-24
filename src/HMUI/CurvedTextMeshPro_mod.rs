use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+CurvedTextMeshPro")]
cordl_type! {
    #[il2cpp("HMUI", "CurvedTextMeshPro", feature = "HMUI+CurvedTextMeshPro")]
    class CurvedTextMeshPro: crate::TMPro::TextMeshProUGUI, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IComponentRefresher,
        }
        fields {
            pub _useScriptableObjectColors: bool,
            pub _colorSo: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _curvedMeshInfos: __il::Gc<__il::Il2CppArray<crate::HMUI::CurvedTextMeshPro_CurvedMeshInfo>>,
            pub _curvedCanvasSettingsHelper: __il::Gc<crate::HMUI::CurvedCanvasSettingsHelper>,
        }
        types {
            #[cfg(feature = "HMUI+CurvedTextMeshPro+CurvedMeshInfo")]
            pub CurvedMeshInfo = crate::HMUI::CurvedTextMeshPro_CurvedMeshInfo;
        }
        methods {
            inst fn FillColors(meshIndex: i32, color32: crate::UnityEngine::Color32) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color32>>;
            inst fn FillUV3s(meshIndex: i32, vertexCount: i32, curve: crate::UnityEngine::Vector2) -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>;
            virtual(142) fn GenerateTextMesh();
            ctor fn New();
            virtual(5) fn OnEnable();
            inst fn UpdateMesh(mesh: __il::Gc<crate::UnityEngine::Mesh>, meshIndex: i32, curveUV: crate::UnityEngine::Vector2, color32: crate::UnityEngine::Color32);
            inst fn __Refresh();
            inst fn _ctor() = ".ctor";
            virtual(22) fn get_color() -> crate::UnityEngine::Color;
            inst fn get_useScriptableObjectColors() -> bool;
            virtual(23) fn set_color(value: crate::UnityEngine::Color);
            inst fn set_useScriptableObjectColors(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_HMUI+CurvedTextMeshPro+CurvedMeshInfo")]
cordl_type! {
    #[il2cpp("HMUI", "CurvedTextMeshPro/CurvedMeshInfo", feature = "HMUI+CurvedTextMeshPro+CurvedMeshInfo")]
    struct CurvedTextMeshPro_CurvedMeshInfo {
        fields {
            pub uvs3: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
        }
    }
}
