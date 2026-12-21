use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+TimelineUndo")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "TimelineUndo", feature = "UnityEngine+Timeline+TimelineUndo")]
    class TimelineUndo: __il::Il2CppObject {
        methods {
            static fn PushDestroyUndo(timeline: __il::Gc<crate::UnityEngine::Timeline::TimelineAsset>, thingToDirty: __il::Gc<crate::UnityEngine::Object>, objectToDestroy: __il::Gc<crate::UnityEngine::Object>);
            static fn PushUndo_Il2CppArray0(thingsToDirty: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Object>>>, operation: __il::Gc<__il::Il2CppString>) = "PushUndo";
            static fn PushUndo_Object1(thingToDirty: __il::Gc<crate::UnityEngine::Object>, operation: __il::Gc<__il::Il2CppString>) = "PushUndo";
            static fn RegisterCreatedObjectUndo(thingCreated: __il::Gc<crate::UnityEngine::Object>, operation: __il::Gc<__il::Il2CppString>);
            static fn UndoName(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn get_undoEnabled() -> bool;
        }
    }
}
