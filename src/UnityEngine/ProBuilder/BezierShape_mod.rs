use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+BezierShape")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "BezierShape", feature = "UnityEngine+ProBuilder+BezierShape")]
    class BezierShape: crate::UnityEngine::MonoBehaviour {
        fields {
            pub points: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ProBuilder::BezierPoint>>,
            pub closeLoop: bool,
            pub radius: f32,
            pub rows: i32,
            pub columns: i32,
            pub smooth: bool,
            pub m_IsEditing: bool,
            pub m_Mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
        }
        methods {
            inst fn Init();
            ctor fn New();
            inst fn Refresh();
            inst fn _ctor() = ".ctor";
            inst fn get_isEditing() -> bool;
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>;
            inst fn set_isEditing(value: bool);
            inst fn set_mesh(value: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>);
        }
    }
}
