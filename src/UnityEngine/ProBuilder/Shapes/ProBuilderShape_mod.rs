use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Shapes+ProBuilderShape")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder.Shapes", "ProBuilderShape", feature = "UnityEngine+ProBuilder+Shapes+ProBuilderShape")]
    class ProBuilderShape: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>,
            pub m_ShapeRotation: crate::UnityEngine::Quaternion,
            pub m_Mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
            pub m_UnmodifiedMeshVersion: u16,
            pub m_Size: crate::UnityEngine::Vector3,
            pub m_EditionBounds: crate::UnityEngine::Bounds,
            pub m_LocalCenter: crate::UnityEngine::Vector3,
        }
        consts {
            k_HelpUrl: &'static str = "https://docs.unity3d.com/Packages/com.unity.probuilder@latest";
            k_IconPath: &'static str = "Packages/com.unity.probuilder/Editor Default Resources/Icons/EditableMesh/EditableMesh.png";
            k_MinHeight: f32 = 0.0001f32;
        }
        methods {
            ctor fn New();
            inst fn OnValidate();
            inst fn Rebuild_2() = "Rebuild";
            inst fn Rebuild_Bounds_Quaternion1(bounds: crate::UnityEngine::Bounds, rotation: crate::UnityEngine::Quaternion) = "Rebuild";
            inst fn Rebuild_Vector3_Quaternion_Bounds0(pivotPosition: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, bounds: crate::UnityEngine::Bounds) = "Rebuild";
            inst fn RotateInsideBounds(deltaRotation: crate::UnityEngine::Quaternion);
            inst fn SetShape(shape: __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>);
            inst fn UpdateBounds(bounds: crate::UnityEngine::Bounds);
            inst fn UpdateShape();
            inst fn _ctor() = ".ctor";
            inst fn get_editionBounds() -> crate::UnityEngine::Bounds;
            inst fn get_isEditable() -> bool;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            inst fn get_shape() -> __il::Gc<crate::UnityEngine::ProBuilder::Shapes::Shape>;
            inst fn get_shapeLocalBounds() -> crate::UnityEngine::Bounds;
            inst fn get_shapeRotation() -> crate::UnityEngine::Quaternion;
            inst fn get_shapeWorldBounds() -> crate::UnityEngine::Bounds;
            inst fn get_shapeWorldCenter() -> crate::UnityEngine::Vector3;
            inst fn get_size() -> crate::UnityEngine::Vector3;
            inst fn set_shapeRotation(value: crate::UnityEngine::Quaternion);
            inst fn set_size(value: crate::UnityEngine::Vector3);
        }
    }
}
