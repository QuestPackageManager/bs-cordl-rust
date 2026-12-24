use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Animation")]
cordl_type! {
    #[il2cpp("UnityEngine", "Animation", feature = "UnityEngine+Animation")]
    class Animation: crate::UnityEngine::Behaviour, marker = UnityObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        types {
            #[cfg(feature = "UnityEngine+Animation+Enumerator")]
            pub Enumerator = crate::UnityEngine::Animation_Enumerator;
        }
        methods {
            inst fn AddClip_AnimationClip_Il2CppString0(clip: __il::Gc<crate::UnityEngine::AnimationClip>, newName: __il::Gc<__il::Il2CppString>) = "AddClip";
            static fn AddClip_Injected(_unity_self: crate::System::IntPtr, clip: crate::System::IntPtr, newName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, firstFrame: i32, lastFrame: i32, addLoopFrame: bool);
            inst fn AddClip_i32_i32_1(clip: __il::Gc<crate::UnityEngine::AnimationClip>, newName: __il::Gc<__il::Il2CppString>, firstFrame: i32, lastFrame: i32) = "AddClip";
            inst fn AddClip_i32_i32__cordl_bool2(clip: __il::Gc<crate::UnityEngine::AnimationClip>, newName: __il::Gc<__il::Il2CppString>, firstFrame: i32, lastFrame: i32, addLoopFrame: bool) = "AddClip";
            inst fn Blend_Il2CppString0(animation: __il::Gc<__il::Il2CppString>) = "Blend";
            static fn Blend_Injected(_unity_self: crate::System::IntPtr, animation: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, targetWeight: f32, fadeLength: f32);
            inst fn Blend_f32_1(animation: __il::Gc<__il::Il2CppString>, targetWeight: f32) = "Blend";
            inst fn Blend_f32_f32_2(animation: __il::Gc<__il::Il2CppString>, targetWeight: f32, fadeLength: f32) = "Blend";
            inst fn CrossFadeQueued_Il2CppString0(animation: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AnimationState> = "CrossFadeQueued";
            static fn CrossFadeQueued_Injected(_unity_self: crate::System::IntPtr, animation: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, fadeLength: f32, queue: crate::UnityEngine::QueueMode, mode: crate::UnityEngine::PlayMode) -> __il::Gc<crate::UnityEngine::AnimationState>;
            inst fn CrossFadeQueued_f32_1(animation: __il::Gc<__il::Il2CppString>, fadeLength: f32) -> __il::Gc<crate::UnityEngine::AnimationState> = "CrossFadeQueued";
            inst fn CrossFadeQueued_f32_QueueMode2(animation: __il::Gc<__il::Il2CppString>, fadeLength: f32, queue: crate::UnityEngine::QueueMode) -> __il::Gc<crate::UnityEngine::AnimationState> = "CrossFadeQueued";
            inst fn CrossFadeQueued_f32_QueueMode_PlayMode3(animation: __il::Gc<__il::Il2CppString>, fadeLength: f32, queue: crate::UnityEngine::QueueMode, mode: crate::UnityEngine::PlayMode) -> __il::Gc<crate::UnityEngine::AnimationState> = "CrossFadeQueued";
            inst fn CrossFade_Il2CppString0(animation: __il::Gc<__il::Il2CppString>) = "CrossFade";
            static fn CrossFade_Injected(_unity_self: crate::System::IntPtr, animation: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, fadeLength: f32, mode: crate::UnityEngine::PlayMode);
            inst fn CrossFade_f32_1(animation: __il::Gc<__il::Il2CppString>, fadeLength: f32) = "CrossFade";
            inst fn CrossFade_f32_PlayMode2(animation: __il::Gc<__il::Il2CppString>, fadeLength: f32, mode: crate::UnityEngine::PlayMode) = "CrossFade";
            inst fn GetClip(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AnimationClip>;
            inst fn GetClipCount() -> i32;
            static fn GetClipCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetState(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AnimationState>;
            inst fn GetStateAtIndex(index: i32) -> __il::Gc<crate::UnityEngine::AnimationState>;
            static fn GetStateAtIndex_Injected(_unity_self: crate::System::IntPtr, index: i32) -> __il::Gc<crate::UnityEngine::AnimationState>;
            inst fn GetStateCount() -> i32;
            static fn GetStateCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            static fn GetState_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> __il::Gc<crate::UnityEngine::AnimationState>;
            inst fn IsPlaying(name: __il::Gc<__il::Il2CppString>) -> bool;
            static fn IsPlaying_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            ctor fn New();
            inst fn PlayDefaultAnimation(mode: crate::UnityEngine::PlayMode) -> bool;
            static fn PlayDefaultAnimation_Injected(_unity_self: crate::System::IntPtr, mode: crate::UnityEngine::PlayMode) -> bool;
            inst fn PlayQueued_Il2CppString0(animation: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AnimationState> = "PlayQueued";
            static fn PlayQueued_Injected(_unity_self: crate::System::IntPtr, animation: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, queue: crate::UnityEngine::QueueMode, mode: crate::UnityEngine::PlayMode) -> __il::Gc<crate::UnityEngine::AnimationState>;
            inst fn PlayQueued_QueueMode1(animation: __il::Gc<__il::Il2CppString>, queue: crate::UnityEngine::QueueMode) -> __il::Gc<crate::UnityEngine::AnimationState> = "PlayQueued";
            inst fn PlayQueued_QueueMode_PlayMode2(animation: __il::Gc<__il::Il2CppString>, queue: crate::UnityEngine::QueueMode, mode: crate::UnityEngine::PlayMode) -> __il::Gc<crate::UnityEngine::AnimationState> = "PlayQueued";
            inst fn Play_0() -> bool = "Play";
            inst fn Play_AnimationPlayMode4(mode: crate::UnityEngine::AnimationPlayMode) -> bool = "Play";
            inst fn Play_Il2CppString2(animation: __il::Gc<__il::Il2CppString>) -> bool = "Play";
            inst fn Play_Il2CppString_AnimationPlayMode5(animation: __il::Gc<__il::Il2CppString>, mode: crate::UnityEngine::AnimationPlayMode) -> bool = "Play";
            inst fn Play_Il2CppString_PlayMode3(animation: __il::Gc<__il::Il2CppString>, mode: crate::UnityEngine::PlayMode) -> bool = "Play";
            static fn Play_Injected(_unity_self: crate::System::IntPtr, animation: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, mode: crate::UnityEngine::PlayMode) -> bool;
            inst fn Play_PlayMode1(mode: crate::UnityEngine::PlayMode) -> bool = "Play";
            inst fn RemoveClipNamed(clipName: __il::Gc<__il::Il2CppString>);
            static fn RemoveClipNamed_Injected(_unity_self: crate::System::IntPtr, clipName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn RemoveClip_AnimationClip0(clip: __il::Gc<crate::UnityEngine::AnimationClip>) = "RemoveClip";
            inst fn RemoveClip_Il2CppString1(clipName: __il::Gc<__il::Il2CppString>) = "RemoveClip";
            static fn RemoveClip_Injected(_unity_self: crate::System::IntPtr, clip: crate::System::IntPtr);
            inst fn RewindNamed(name: __il::Gc<__il::Il2CppString>);
            static fn RewindNamed_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn Rewind_0() = "Rewind";
            inst fn Rewind_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = "Rewind";
            static fn Rewind_Injected(_unity_self: crate::System::IntPtr);
            inst fn Sample();
            static fn Sample_Injected(_unity_self: crate::System::IntPtr);
            inst fn StopNamed(name: __il::Gc<__il::Il2CppString>);
            static fn StopNamed_Injected(_unity_self: crate::System::IntPtr, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn Stop_0() = "Stop";
            inst fn Stop_Il2CppString1(name: __il::Gc<__il::Il2CppString>) = "Stop";
            static fn Stop_Injected(_unity_self: crate::System::IntPtr);
            inst fn SyncLayer(layer: i32);
            static fn SyncLayer_Injected(_unity_self: crate::System::IntPtr, layer: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_Item(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::AnimationState>;
            inst fn get_animateOnlyIfVisible() -> bool;
            static fn get_animateOnlyIfVisible_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_animatePhysics() -> bool;
            static fn get_animatePhysics_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_clip() -> __il::Gc<crate::UnityEngine::AnimationClip>;
            static fn get_clip_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn get_cullingType() -> crate::UnityEngine::AnimationCullingType;
            static fn get_cullingType_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AnimationCullingType;
            inst fn get_isPlaying() -> bool;
            static fn get_isPlaying_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_localBounds() -> crate::UnityEngine::Bounds;
            static fn get_localBounds_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bounds>);
            inst fn get_playAutomatically() -> bool;
            static fn get_playAutomatically_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_updateMode() -> crate::UnityEngine::AnimationUpdateMode;
            static fn get_updateMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::AnimationUpdateMode;
            inst fn get_wrapMode() -> crate::UnityEngine::WrapMode;
            static fn get_wrapMode_Injected(_unity_self: crate::System::IntPtr) -> crate::UnityEngine::WrapMode;
            inst fn set_animateOnlyIfVisible(value: bool);
            static fn set_animateOnlyIfVisible_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_animatePhysics(value: bool);
            static fn set_animatePhysics_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_clip(value: __il::Gc<crate::UnityEngine::AnimationClip>);
            static fn set_clip_Injected(_unity_self: crate::System::IntPtr, value: crate::System::IntPtr);
            inst fn set_cullingType(value: crate::UnityEngine::AnimationCullingType);
            static fn set_cullingType_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::AnimationCullingType);
            inst fn set_localBounds(value: crate::UnityEngine::Bounds);
            static fn set_localBounds_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Bounds>);
            inst fn set_playAutomatically(value: bool);
            static fn set_playAutomatically_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_updateMode(value: crate::UnityEngine::AnimationUpdateMode);
            static fn set_updateMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::AnimationUpdateMode);
            inst fn set_wrapMode(value: crate::UnityEngine::WrapMode);
            static fn set_wrapMode_Injected(_unity_self: crate::System::IntPtr, value: crate::UnityEngine::WrapMode);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Animation+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine", "Animation/Enumerator", feature = "UnityEngine+Animation+Enumerator")]
    class Animation_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub m_Outer: __il::Gc<crate::UnityEngine::Animation>,
            pub m_CurrentIndex: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(outer: __il::Gc<crate::UnityEngine::Animation>);
            inst fn Reset();
            inst fn _ctor(outer: __il::Gc<crate::UnityEngine::Animation>) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
