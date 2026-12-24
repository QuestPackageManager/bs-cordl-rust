use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupGridLayouter")]
cordl_type! {
    #[il2cpp("", "LightGroupGridLayouter", feature = "LightGroupGridLayouter")]
    class LightGroupGridLayouter: crate::GlobalNamespace::LightGroupSubsystem, marker = UnityObject {
        fields {
            pub _columns: i32,
            pub _columnStep: crate::UnityEngine::Vector3,
            pub _columnsFromCenter: bool,
            pub _rowStep: crate::UnityEngine::Vector3,
            pub _rowsFromCenter: bool,
            pub _transposeOrder: bool,
            pub _alternateOrder: bool,
            pub _defaultRotation: crate::UnityEngine::Vector3,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
