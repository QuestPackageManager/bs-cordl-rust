use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CopyPosition")]
cordl_type! {
    #[il2cpp("", "CopyPosition", feature = "CopyPosition")]
    class CopyPosition: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub source: __il::Gc<crate::UnityEngine::Transform>,
        }
        types {
            #[cfg(feature = "CopyPosition+CopyPositionUpdater")]
            pub CopyPositionUpdater = crate::GlobalNamespace::CopyPosition_CopyPositionUpdater;
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn Refresh();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CopyPosition+CopyPositionUpdater")]
cordl_type! {
    #[il2cpp("", "CopyPosition/CopyPositionUpdater", feature = "CopyPosition+CopyPositionUpdater")]
    class CopyPosition_CopyPositionUpdater: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _copyPositions: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::CopyPosition>>>,
        }
        methods {
            static fn Add(copyPosition: __il::Gc<crate::GlobalNamespace::CopyPosition>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
