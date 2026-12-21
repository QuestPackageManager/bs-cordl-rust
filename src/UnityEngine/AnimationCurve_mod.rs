use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+AnimationCurve")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationCurve", feature = "UnityEngine+AnimationCurve")]
    class AnimationCurve: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::AnimationCurve>>,
        }
        fields {
            pub m_Ptr: crate::System::IntPtr,
            pub m_RequiresNativeCleanup: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+AnimationCurve+BindingsMarshaller")]
            pub BindingsMarshaller = crate::UnityEngine::AnimationCurve_BindingsMarshaller;
        }
        methods {
            static fn AddKey_Injected(_unity_self: crate::System::IntPtr, _cordl_time: f32, value: f32) -> i32;
            inst fn AddKey_Internal(key: crate::UnityEngine::Keyframe) -> i32;
            static fn AddKey_Internal_Injected(_unity_self: crate::System::IntPtr, key: __il::ByRef<crate::UnityEngine::Keyframe>) -> i32;
            inst fn AddKey_Keyframe1(key: crate::UnityEngine::Keyframe) -> i32 = "AddKey";
            inst fn AddKey_f32_f32_0(_cordl_time: f32, value: f32) -> i32 = "AddKey";
            inst fn ClearKeys();
            static fn ClearKeys_Injected(_unity_self: crate::System::IntPtr);
            inst fn CopyFrom(other: __il::Gc<crate::UnityEngine::AnimationCurve>);
            static fn EaseInOut(timeStart: f32, valueStart: f32, timeEnd: f32, valueEnd: f32) -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            inst fn Equals_AnimationCurve1(other: __il::Gc<crate::UnityEngine::AnimationCurve>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(o: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Evaluate(_cordl_time: f32) -> f32;
            static fn Evaluate_Injected(_unity_self: crate::System::IntPtr, _cordl_time: f32) -> f32;
            virtual(1) fn Finalize();
            virtual(2) fn GetHashCode() -> i32;
            static fn GetHashCode_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetKey(index: i32) -> crate::UnityEngine::Keyframe;
            static fn GetKey_Injected(_unity_self: crate::System::IntPtr, index: i32, ret: __il::ByRefMut<crate::UnityEngine::Keyframe>);
            inst fn GetKeys() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>;
            static fn GetKeys_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Bindings::BlittableArrayWrapper>);
            inst fn Internal_CopyFrom(other: crate::System::IntPtr);
            static fn Internal_CopyFrom_Injected(_unity_self: crate::System::IntPtr, other: crate::System::IntPtr);
            static fn Internal_Create(keys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>) -> crate::System::IntPtr;
            static fn Internal_Create_Injected(keys: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> crate::System::IntPtr;
            static fn Internal_Destroy(ptr: crate::System::IntPtr);
            inst fn Internal_Equals(other: crate::System::IntPtr) -> bool;
            static fn Internal_Equals_Injected(_unity_self: crate::System::IntPtr, other: crate::System::IntPtr) -> bool;
            static fn Linear(timeStart: f32, valueStart: f32, timeEnd: f32, valueEnd: f32) -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            inst fn MoveKey(index: i32, key: crate::UnityEngine::Keyframe) -> i32;
            static fn MoveKey_Injected(_unity_self: crate::System::IntPtr, index: i32, key: __il::ByRef<crate::UnityEngine::Keyframe>) -> i32;
            ctor fn New_1();
            ctor fn New_Il2CppArray0(keys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>);
            ctor fn New_IntPtr__cordl_bool2(ptr: crate::System::IntPtr, ownMemory: bool);
            inst fn RemoveKey(index: i32);
            static fn RemoveKey_Injected(_unity_self: crate::System::IntPtr, index: i32);
            inst fn SetKeys(keys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>);
            static fn SetKeys_Injected(_unity_self: crate::System::IntPtr, keys: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            inst fn SmoothTangents(index: i32, weight: f32);
            static fn SmoothTangents_Injected(_unity_self: crate::System::IntPtr, index: i32, weight: f32);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppArray0(keys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>) = ".ctor";
            inst fn _ctor_IntPtr__cordl_bool2(ptr: crate::System::IntPtr, ownMemory: bool) = ".ctor";
            inst fn get_Item(index: i32) -> crate::UnityEngine::Keyframe;
            inst fn get_keys() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>;
            inst fn get_length() -> i32;
            static fn get_length_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_keys(value: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Keyframe>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+AnimationCurve+BindingsMarshaller")]
cordl_type! {
    #[il2cpp("UnityEngine", "AnimationCurve/BindingsMarshaller", feature = "UnityEngine+AnimationCurve+BindingsMarshaller")]
    class AnimationCurve_BindingsMarshaller: __il::Il2CppObject {
        methods {
            static fn ConvertToManaged(ptr: crate::System::IntPtr) -> __il::Gc<crate::UnityEngine::AnimationCurve>;
            static fn ConvertToNative(animationCurve: __il::Gc<crate::UnityEngine::AnimationCurve>) -> crate::System::IntPtr;
        }
    }
}
