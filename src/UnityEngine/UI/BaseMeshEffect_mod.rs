use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+BaseMeshEffect")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "BaseMeshEffect", feature = "UnityEngine+UI+BaseMeshEffect")]
    class BaseMeshEffect: crate::UnityEngine::EventSystems::UIBehaviour, contract = BaseMeshEffect_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::IMeshModifier,
        }
        fields {
            pub m_Graphic: __il::Gc<crate::UnityEngine::UI::Graphic>,
        }
        methods {
            virtual(19) fn ModifyMesh_Mesh0(mesh: __il::Gc<crate::UnityEngine::Mesh>) = "ModifyMesh";
            abstract(20) fn ModifyMesh_VertexHelper1(vh: __il::Gc<crate::UnityEngine::UI::VertexHelper>) = "ModifyMesh";
            ctor fn New();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_graphic() -> __il::Gc<crate::UnityEngine::UI::Graphic>;
        }
    }
}
