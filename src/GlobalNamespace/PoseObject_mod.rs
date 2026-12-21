use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PoseObject")]
cordl_type! {
    #[il2cpp("", "PoseObject", feature = "PoseObject")]
    class PoseObject: __il::Il2CppObject {
        fields {
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _poseObjectId: __il::Gc<crate::GlobalNamespace::PoseObjectIdSO>,
        }
        methods {
            ctor fn New(transform: __il::Gc<crate::UnityEngine::Transform>, poseObjectId: __il::Gc<crate::GlobalNamespace::PoseObjectIdSO>);
            inst fn _ctor(transform: __il::Gc<crate::UnityEngine::Transform>, poseObjectId: __il::Gc<crate::GlobalNamespace::PoseObjectIdSO>) = ".ctor";
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_objectTransform() -> __il::Gc<crate::UnityEngine::Transform>;
        }
    }
}
