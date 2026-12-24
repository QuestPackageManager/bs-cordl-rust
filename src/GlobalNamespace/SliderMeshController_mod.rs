use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SliderMeshController")]
cordl_type! {
    #[il2cpp("", "SliderMeshController", feature = "SliderMeshController")]
    class SliderMeshController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _numberOfFixedVertexPathSegments: i32,
            pub _controlPointDistancePerSqrtNotesDistance: f32,
            pub _middleAnchorPointOffsetAmount: f32,
            pub _middleControlPointZDistanceModifier: f32,
            pub _middleControlPointYDistanceModifier: f32,
            pub _middleControlPointXDistanceModifier: f32,
            pub _sliderMeshConstructor: __il::Gc<crate::GlobalNamespace::SliderMeshConstructor>,
            pub _pathsHolder: __il::Gc<crate::GlobalNamespace::PathsHolder>,
            pub _reusableAnchorsList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub _reusableControlPointsArray4: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _reusableControlPointsArray2: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
        }
        consts {
            kDefaultGameNoteSize: f32 = 0.45f32;
        }
        methods {
            inst fn CreateBezierPathAndMesh(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, headNotePos: crate::UnityEngine::Vector3, tailNotePos: crate::UnityEngine::Vector3, headRotation: i32, tailRotation: i32, jumpSpeed: f32, noteUniformScale: f32);
            static fn CutDirectionToControlPointPosition(noteCutDirection: crate::GlobalNamespace::NoteCutDirection, angleOffset: f32) -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            inst fn get_pathLength() -> f32;
            inst fn get_pathsHolder() -> __il::Gc<crate::GlobalNamespace::PathsHolder>;
        }
    }
}
