use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableOutputExtensions")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableOutputExtensions", feature = "UnityEngine+Playables+PlayableOutputExtensions")]
    class PlayableOutputExtensions: __il::Il2CppObject {
        methods {
            static fn AddNotificationReceiver<U>(output: U, receiver: __il::Gc<crate::UnityEngine::Playables::INotificationReceiver>);
            static fn GetSourceOutputPort<U>(output: U) -> i32;
            static fn GetSourcePlayable<U>(output: U) -> crate::UnityEngine::Playables::Playable;
            static fn GetUserData<U>(output: U) -> __il::Gc<crate::UnityEngine::Object>;
            static fn PushNotification<U>(output: U, origin: crate::UnityEngine::Playables::Playable, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
            static fn SetReferenceObject<U>(output: U, value: __il::Gc<crate::UnityEngine::Object>);
            static fn SetSourcePlayable<U, V>(output: U, value: V, port: i32);
            static fn SetUserData<U>(output: U, value: __il::Gc<crate::UnityEngine::Object>);
            static fn SetWeight<U>(output: U, value: f32);
        }
    }
}
