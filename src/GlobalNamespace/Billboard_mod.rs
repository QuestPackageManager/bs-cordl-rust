use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Billboard")]
cordl_type! {
    #[il2cpp("", "Billboard", feature = "Billboard")]
    class Billboard: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _rotationMode: crate::GlobalNamespace::Billboard_RotationMode,
            pub _flipDirection: bool,
            pub _transform: __il::Gc<crate::UnityEngine::Transform>,
        }
        types {
            #[cfg(feature = "Billboard+RotationMode")]
            pub RotationMode = crate::GlobalNamespace::Billboard_RotationMode;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnWillRenderObject();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Billboard+RotationMode")]
cordl_type! {
    #[il2cpp("", "Billboard/RotationMode")]
    enum Billboard_RotationMode: i32 {
        AllAxis = 0i32,
        XAxis = 1i32,
        YAxis = 2i32,
        ZAxis = 3i32,
    }
}
