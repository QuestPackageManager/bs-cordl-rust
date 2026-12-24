use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DisappearingArrowControllerBase_1")]
cordl_type! {
    #[il2cpp("", "DisappearingArrowControllerBase`1", feature = "DisappearingArrowControllerBase_1")]
    class DisappearingArrowControllerBase_1<T>: crate::UnityEngine::MonoBehaviour, contract = DisappearingArrowControllerBase_1_Methods, marker = UnityObject {
        fields {
            pub _transparentObjectMaterialPropertyBlocks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MaterialPropertyBlockController>>>,
            pub _cubeMeshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _arrowCutoutEffect: __il::Gc<crate::GlobalNamespace::CutoutEffect>,
            pub _disappearingNormalStart: f32,
            pub _disappearingNormalEnd: f32,
            pub _disappearingGhostStart: f32,
            pub _disappearingGhostEnd: f32,
            pub _prevArrowTransparency: f32,
            pub _minDistance: f32,
            pub _maxDistance: f32,
            pub _hideMesh: bool,
            pub _fadeArrow: bool,
        }
        methods {
            inst fn Awake();
            inst fn CalculateMinMaxDistance();
            inst fn HandleCubeNoteControllerDidInit(gameNoteController: T);
            inst fn HandleNoteMovementNoteDidMoveInJumpPhase();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SetArrowTransparency(arrowTransparency: f32);
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_gameNoteController() -> T;
        }
    }
}
