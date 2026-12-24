use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICubeNoteControllerInitializable_1")]
cordl_type! {
    #[il2cpp("", "ICubeNoteControllerInitializable`1", feature = "ICubeNoteControllerInitializable_1")]
    interface ICubeNoteControllerInitializable_1<T>, contract = ICubeNoteControllerInitializable_1_Methods {
        methods {
            virtual(0) fn add_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<T>>);
            virtual(1) fn remove_cubeNoteControllerDidInitEvent(value: __il::Gc<crate::System::Action_1<T>>);
        }
    }
}
