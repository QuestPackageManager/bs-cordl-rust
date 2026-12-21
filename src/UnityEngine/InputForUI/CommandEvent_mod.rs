use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+CommandEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "CommandEvent", feature = "UnityEngine+InputForUI+CommandEvent")]
    struct CommandEvent {
        implements {
            crate::UnityEngine::InputForUI::IEventProperties,
        }
        fields {
            pub _cordl_type: crate::UnityEngine::InputForUI::CommandEvent_Type,
            pub command: crate::UnityEngine::InputForUI::CommandEvent_Command,
            pub _timestamp_k__BackingField: crate::Unity::IntegerTime::DiscreteTime,
            pub _eventSource_k__BackingField: crate::UnityEngine::InputForUI::EventSource,
            pub _playerId_k__BackingField: u32,
            pub _eventModifiers_k__BackingField: crate::UnityEngine::InputForUI::EventModifiers,
        }
        types {
            #[cfg(feature = "UnityEngine+InputForUI+CommandEvent+Command")]
            pub Command = crate::UnityEngine::InputForUI::CommandEvent_Command;
            #[cfg(feature = "UnityEngine+InputForUI+CommandEvent+Type")]
            pub Type = crate::UnityEngine::InputForUI::CommandEvent_Type;
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn get_eventModifiers() -> crate::UnityEngine::InputForUI::EventModifiers;
            inst fn get_eventSource() -> crate::UnityEngine::InputForUI::EventSource;
            inst fn set_eventModifiers(value: crate::UnityEngine::InputForUI::EventModifiers);
            inst fn set_eventSource(value: crate::UnityEngine::InputForUI::EventSource);
            inst fn set_playerId(value: u32);
            inst fn set_timestamp(value: crate::Unity::IntegerTime::DiscreteTime);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+CommandEvent+Command")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "CommandEvent/Command")]
    enum CommandEvent_Command: i32 {
        ColorPickerChanged = 21i32,
        Copy = 2i32,
        Cut = 1i32,
        Delete = 9i32,
        DeselectAll = 5i32,
        Duplicate = 7i32,
        EyeDropperCancelled = 20i32,
        EyeDropperClicked = 19i32,
        EyeDropperUpdate = 18i32,
        Find = 11i32,
        FrameSelected = 22i32,
        FrameSelectedWithLock = 23i32,
        Invalid = 0i32,
        InvertSelection = 6i32,
        ModifierKeysChanged = 17i32,
        NewKeyboardFocus = 16i32,
        OnLostFocus = 15i32,
        Paste = 3i32,
        Rename = 8i32,
        SelectAll = 4i32,
        SelectChildren = 12i32,
        SelectPrefabRoot = 13i32,
        SoftDelete = 10i32,
        UndoRedoPerformed = 14i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputForUI+CommandEvent+Type")]
cordl_type! {
    #[il2cpp("UnityEngine.InputForUI", "CommandEvent/Type")]
    enum CommandEvent_Type: i32 {
        Execute = 2i32,
        Validate = 1i32,
    }
}
