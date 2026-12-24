use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_SubMeshUI")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_SubMeshUI", feature = "TMPro+TMP_SubMeshUI")]
    class TMP_SubMeshUI: crate::UnityEngine::UI::MaskableGraphic, marker = UnityObject {
        fields {
            pub m_fontAsset: __il::Gc<crate::TMPro::TMP_FontAsset>,
            pub m_spriteAsset: __il::Gc<crate::TMPro::TMP_SpriteAsset>,
            pub m_material: __il::Gc<crate::UnityEngine::Material>,
            pub m_sharedMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_fallbackMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_fallbackSourceMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub m_isDefaultMaterial: bool,
            pub m_padding: f32,
            pub m_mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub m_TextComponent: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub m_isRegisteredForEvents: bool,
            pub m_materialDirty: bool,
            pub m_materialReferenceIndex: i32,
            pub m_RootCanvasTransform: __il::Gc<crate::UnityEngine::Transform>,
        }
        methods {
            static fn AddSubTextObject(textComponent: __il::Gc<crate::TMPro::TextMeshProUGUI>, materialReference: crate::TMPro::MaterialReference) -> __il::Gc<crate::TMPro::TMP_SubMeshUI>;
            inst fn CreateMaterialInstance(source: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            virtual(59) fn Cull(clipRect: crate::UnityEngine::Rect, validRect: bool);
            inst fn GetMaterial_0() -> __il::Gc<crate::UnityEngine::Material> = "GetMaterial";
            inst fn GetMaterial_Material1(mat: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material> = "GetMaterial";
            virtual(58) fn GetModifiedMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn GetPaddingForMaterial_0() -> f32 = "GetPaddingForMaterial";
            inst fn GetPaddingForMaterial_Material1(mat: __il::Gc<crate::UnityEngine::Material>) -> f32 = "GetPaddingForMaterial";
            inst fn GetRootCanvasTransform() -> __il::Gc<crate::UnityEngine::Transform>;
            inst fn GetSharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            ctor fn New();
            virtual(8) fn OnDestroy();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(12) fn OnTransformParentChanged();
            virtual(37) fn Rebuild(update: crate::UnityEngine::UI::CanvasUpdate);
            virtual(63) fn RecalculateClipping();
            inst fn RefreshMaterial();
            virtual(26) fn SetAllDirty();
            virtual(27) fn SetLayoutDirty();
            virtual(29) fn SetMaterialDirty();
            inst fn SetPivotDirty();
            inst fn SetSharedMaterial(mat: __il::Gc<crate::UnityEngine::Material>);
            virtual(28) fn SetVerticesDirty();
            virtual(41) fn UpdateGeometry();
            virtual(40) fn UpdateMaterial();
            inst fn UpdateMeshPadding(isExtraPadding: bool, isUsingBold: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_fallbackMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_fallbackSourceMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_fontAsset() -> __il::Gc<crate::TMPro::TMP_FontAsset>;
            inst fn get_isDefaultMaterial() -> bool;
            virtual(35) fn get_mainTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            virtual(32) fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            virtual(34) fn get_materialForRendering() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_padding() -> f32;
            inst fn get_sharedMaterial() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_spriteAsset() -> __il::Gc<crate::TMPro::TMP_SpriteAsset>;
            inst fn get_textComponent() -> __il::Gc<crate::TMPro::TMP_Text>;
            inst fn set_fallbackMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_fallbackSourceMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_fontAsset(value: __il::Gc<crate::TMPro::TMP_FontAsset>);
            inst fn set_isDefaultMaterial(value: bool);
            virtual(33) fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn set_padding(value: f32);
            inst fn set_sharedMaterial(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_spriteAsset(value: __il::Gc<crate::TMPro::TMP_SpriteAsset>);
        }
    }
}
