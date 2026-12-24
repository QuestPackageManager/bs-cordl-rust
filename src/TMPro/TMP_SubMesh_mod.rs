use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SubMesh")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SubMesh", feature = "TMPro+TMP_SubMesh")]
    class TMP_SubMesh: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub m_spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub m_material: __il::Gc<crate::UnityEngine::Material>,
            pub m_sharedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_fallbackMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_fallbackSourceMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_isDefaultMaterial: bool,
            pub m_padding: f32,
            pub m_renderer: __il::Gc<crate::UnityEngine::Renderer>,
            pub m_meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub m_mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_TextComponent: __il::Gc<crate::TMPro::TextMeshPro>,
            pub m_isRegisteredForEvents: bool,
        }
        methods {
            static fn AddSubTextObject(textComponent: __il::Gc<crate::TMPro::TextMeshPro>, materialReference: crate::TMPro::MaterialReference) -> __il::Gc<crate::TMPro::TMP_SubMesh>;
            inst fn CreateMaterialInstance(source: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn DestroySelf();
            inst fn GetMaterial(mat: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetPaddingForMaterial() -> f32;
            inst fn GetSharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn SetMaterialDirty();
            inst fn SetSharedMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            inst fn SetVerticesDirty();
            inst fn UpdateMaterial();
            inst fn UpdateMeshPadding(isExtraPadding: bool, isUsingBold: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_fallbackMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_fallbackSourceMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_fontAsset() -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            inst fn get_isDefaultMaterial() -> bool;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_meshFilter() -> __il::Gc<crate::UnityEngine::MeshFilter>;
            inst fn get_padding() -> f32;
            inst fn get_renderer() -> __il::Gc<crate::UnityEngine::Renderer>;
            inst fn get_sharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_spriteAsset() -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            inst fn get_textComponent() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn set_fallbackMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_fallbackSourceMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_fontAsset(value: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn set_isDefaultMaterial(value: bool);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn set_padding(value: f32);
            inst fn set_sharedMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_spriteAsset(value: __il::Gc<crate::TMPro::TMP_SpriteAsset>);
        }
    }
}
