use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ObjectsMovementRecorderEditorInstaller")]
cordl_type! {
    #[il2cpp("", "ObjectsMovementRecorderEditorInstaller", feature = "ObjectsMovementRecorderEditorInstaller")]
    class ObjectsMovementRecorderEditorInstaller: crate::Zenject::MonoInstaller, marker = UnityObject {
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
