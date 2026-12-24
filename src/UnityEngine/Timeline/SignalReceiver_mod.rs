use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SignalReceiver")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SignalReceiver", feature = "UnityEngine+Timeline+SignalReceiver")]
    class SignalReceiver: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::INotificationReceiver,
        }
        fields {
            pub m_Events: __il::Gc<crate::UnityEngine::Timeline::SignalReceiver_EventKeyValue>,
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+SignalReceiver+EventKeyValue")]
            pub EventKeyValue = crate::UnityEngine::Timeline::SignalReceiver_EventKeyValue;
        }
        methods {
            inst fn AddEmptyReaction(reaction: __il::Gc<crate::UnityEngine::Events::UnityEvent>) -> i32;
            inst fn AddReaction(asset: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>, reaction: __il::Gc<crate::UnityEngine::Events::UnityEvent>);
            inst fn ChangeReactionAtIndex(idx: i32, reaction: __il::Gc<crate::UnityEngine::Events::UnityEvent>);
            inst fn ChangeSignalAtIndex(idx: i32, newKey: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>);
            inst fn Count() -> i32;
            inst fn GetReaction(key: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>) -> __il::Gc<crate::UnityEngine::Events::UnityEvent>;
            inst fn GetReactionAtIndex(idx: i32) -> __il::Gc<crate::UnityEngine::Events::UnityEvent>;
            inst fn GetRegisteredSignals() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Timeline::SignalAsset>>>;
            inst fn GetSignalAssetAtIndex(idx: i32) -> __il::Gc<crate::UnityEngine::Timeline::SignalAsset>;
            ctor fn New();
            inst fn OnEnable();
            inst fn OnNotify(origin: crate::UnityEngine::Playables::Playable, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
            inst fn Remove(asset: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>);
            inst fn RemoveAtIndex(idx: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SignalReceiver+EventKeyValue")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SignalReceiver/EventKeyValue", feature = "UnityEngine+Timeline+SignalReceiver+EventKeyValue")]
    class SignalReceiver_EventKeyValue: __il::Il2CppObject {
        fields {
            pub m_Signals: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::SignalAsset>>>,
            pub m_Events: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::UnityEvent>>>,
        }
        methods {
            inst fn Append(key: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>, value: __il::Gc<crate::UnityEngine::Events::UnityEvent>);
            ctor fn New();
            inst fn Remove_SignalAsset1(key: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>) = "Remove";
            inst fn Remove_i32_0(idx: i32) = "Remove";
            inst fn TryGetValue(key: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>, value: __il::ByRefMut<__il::Gc<crate::UnityEngine::Events::UnityEvent>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_events() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::UnityEvent>>>;
            inst fn get_signals() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Timeline::SignalAsset>>>;
        }
    }
}
