use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableOutputHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableOutputHandle", feature = "UnityEngine+Playables+PlayableOutputHandle")]
    struct PlayableOutputHandle {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::Playables::PlayableOutputHandle>,
        }
        fields {
            pub m_Handle: crate::System::IntPtr,
            pub m_Version: u32,
        }
        methods {
            inst fn AddNotificationReceiver(receiver: __il::Gc<crate::UnityEngine::Playables::INotificationReceiver>);
            static fn CompareVersion(lhs: crate::UnityEngine::Playables::PlayableOutputHandle, rhs: crate::UnityEngine::Playables::PlayableOutputHandle) -> bool;
            virtual(0) fn Equals_Il2CppObject0(p: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_PlayableOutputHandle1(other: crate::UnityEngine::Playables::PlayableOutputHandle) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetPlayableOutputType() -> __il::Gc<crate::System::Type>;
            inst fn GetSourceOutputPort() -> i32;
            inst fn GetSourcePlayable() -> crate::UnityEngine::Playables::PlayableHandle;
            static fn GetSourcePlayable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, ret: __il::ByRefMut<crate::UnityEngine::Playables::PlayableHandle>);
            inst fn GetUserData() -> __il::Gc<crate::UnityEngine::Object>;
            static fn GetUserData_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>) -> crate::System::IntPtr;
            inst fn IsPlayableOutputOfType<T>() -> bool;
            inst fn IsValid() -> bool;
            inst fn PushNotification(origin: crate::UnityEngine::Playables::PlayableHandle, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
            static fn PushNotification_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, origin: __il::ByRef<crate::UnityEngine::Playables::PlayableHandle>, notification: __il::Gc<crate::UnityEngine::Playables::INotification>, context: __il::Gc<__il::Il2CppObject>);
            inst fn SetReferenceObject(target: __il::Gc<crate::UnityEngine::Object>);
            static fn SetReferenceObject_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, target: crate::System::IntPtr);
            inst fn SetSourcePlayable(target: crate::UnityEngine::Playables::PlayableHandle, port: i32);
            static fn SetSourcePlayable_Injected(_unity_self: __il::ByRefMut<crate::UnityEngine::Playables::PlayableOutputHandle>, target: __il::ByRef<crate::UnityEngine::Playables::PlayableHandle>, port: i32);
            inst fn SetUserData(target: __il::Gc<crate::UnityEngine::Object>);
            inst fn SetWeight(weight: f32);
            static fn get_Null() -> crate::UnityEngine::Playables::PlayableOutputHandle;
            static fn op_Equality(lhs: crate::UnityEngine::Playables::PlayableOutputHandle, rhs: crate::UnityEngine::Playables::PlayableOutputHandle) -> bool;
        }
    }
}
