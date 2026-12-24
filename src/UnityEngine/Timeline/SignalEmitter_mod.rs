use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+SignalEmitter")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "SignalEmitter", feature = "UnityEngine+Timeline+SignalEmitter")]
    class SignalEmitter: crate::UnityEngine::Timeline::Marker, marker = UnityObject {
        implements {
            crate::UnityEngine::Playables::INotification,
            crate::UnityEngine::Timeline::INotificationOptionProvider,
        }
        fields {
            pub m_Retroactive: bool,
            pub m_EmitOnce: bool,
            pub m_Asset: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Playables_INotification_get_id() -> crate::UnityEngine::PropertyName = "UnityEngine.Playables.INotification.get_id";
            inst fn UnityEngine_Timeline_INotificationOptionProvider_get_flags() -> crate::UnityEngine::Timeline::NotificationFlags = "UnityEngine.Timeline.INotificationOptionProvider.get_flags";
            inst fn _ctor() = ".ctor";
            inst fn get_asset() -> __il::Gc<crate::UnityEngine::Timeline::SignalAsset>;
            inst fn get_emitOnce() -> bool;
            inst fn get_retroactive() -> bool;
            inst fn set_asset(value: __il::Gc<crate::UnityEngine::Timeline::SignalAsset>);
            inst fn set_emitOnce(value: bool);
            inst fn set_retroactive(value: bool);
        }
    }
}
