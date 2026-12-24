use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+RawImage")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "RawImage", feature = "UnityEngine+UI+RawImage")]
    class RawImage: crate::UnityEngine::UI::MaskableGraphic, marker = UnityObject {
        fields {
            pub m_Texture: __il::Gc<crate::UnityEngine::Texture>,
            pub m_UVRect: crate::UnityEngine::Rect,
        }
        methods {
            ctor fn New();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(44) fn OnPopulateMesh(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>);
            virtual(45) fn SetNativeSize();
            inst fn _ctor() = ".ctor";
            virtual(35) fn get_mainTexture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_texture() -> __il::Gc<crate::UnityEngine::Texture>;
            inst fn get_uvRect() -> crate::UnityEngine::Rect;
            inst fn set_texture(value: __il::Gc<crate::UnityEngine::Texture>);
            inst fn set_uvRect(value: crate::UnityEngine::Rect);
        }
    }
}
