use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_JumpReceiver")]
cordl_type! {
    #[il2cpp("", "JumpReceiver", feature = "JumpReceiver")]
    class JumpReceiver: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::INotificationReceiver,
        }
        fields {
            pub _jumpToDestinationValid_k__BackingField: bool,
        }
        methods {
            ctor fn New();
            inst fn OnNotify(origin: crate::UnityEngine::Playables::Playable, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_jumpToDestinationValid() -> bool;
            inst fn set_jumpToDestinationValid(value: bool);
        }
    }
}
