use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+PolyShape")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "PolyShape", feature = "UnityEngine+ProBuilder+PolyShape")]
    class PolyShape: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub m_Mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
            pub m_Points: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub m_Extrude: f32,
            pub m_EditMode: crate::UnityEngine::ProBuilder::PolyShape_PolyEditMode,
            pub m_FlipNormals: bool,
            pub isOnGrid: bool,
        }
        consts {
            k_HelpUrl: &'static str = "https://docs.unity3d.com/Packages/com.unity.probuilder@latest";
            k_IconPath: &'static str = "Packages/com.unity.probuilder/Editor Default Resources/Icons/EditableMesh/EditableMesh.png";
        }
        types {
            #[cfg(feature = "UnityEngine+ProBuilder+PolyShape+PolyEditMode")]
            pub PolyEditMode = crate::UnityEngine::ProBuilder::PolyShape_PolyEditMode;
        }
        methods {
            inst fn IsSnapEnabled() -> bool;
            ctor fn New();
            inst fn SetControlPoints(points: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>);
            inst fn _ctor() = ".ctor";
            inst fn get_controlPoints() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<crate::UnityEngine::Vector3>>;
            inst fn get_extrude() -> f32;
            inst fn get_flipNormals() -> bool;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            inst fn get_polyEditMode() -> crate::UnityEngine::ProBuilder::PolyShape_PolyEditMode;
            inst fn set_extrude(value: f32);
            inst fn set_flipNormals(value: bool);
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
            inst fn set_polyEditMode(value: crate::UnityEngine::ProBuilder::PolyShape_PolyEditMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+PolyShape+PolyEditMode")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "PolyShape/PolyEditMode")]
    enum PolyShape_PolyEditMode: i32 {
        Edit = 3i32,
        Height = 2i32,
        None = 0i32,
        Path = 1i32,
    }
}
