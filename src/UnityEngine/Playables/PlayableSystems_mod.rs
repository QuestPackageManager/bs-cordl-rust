use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableSystems")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableSystems", feature = "UnityEngine+Playables+PlayableSystems")]
    class PlayableSystems: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Playables+PlayableSystems+DataPlayableOutputList")]
            pub DataPlayableOutputList = crate::UnityEngine::Playables::PlayableSystems_DataPlayableOutputList;
            #[cfg(feature = "UnityEngine+Playables+PlayableSystems+PlayableSystemDelegate")]
            pub PlayableSystemDelegate = crate::UnityEngine::Playables::PlayableSystems_PlayableSystemDelegate;
            #[cfg(feature = "UnityEngine+Playables+PlayableSystems+PlayableSystemStage")]
            pub PlayableSystemStage = crate::UnityEngine::Playables::PlayableSystems_PlayableSystemStage;
        }
        methods {
            static fn CombineTypeAndIndex(typeIndex: i32, stage: crate::UnityEngine::Playables::PlayableSystems_PlayableSystemStage) -> i32;
            static fn Internal_CallSystemDelegate(systemIndex: i32, stage: crate::UnityEngine::Playables::PlayableSystems_PlayableSystemStage, outputsPtr: crate::System::IntPtr, numOutputs: i32) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableSystems+DataPlayableOutputList")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableSystems/DataPlayableOutputList", feature = "UnityEngine+Playables+PlayableSystems+DataPlayableOutputList")]
    class PlayableSystems_DataPlayableOutputList: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerable_1<crate::UnityEngine::Playables::DataPlayableOutput>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<crate::UnityEngine::Playables::DataPlayableOutput>,
            crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::Playables::DataPlayableOutput>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Outputs: __il::Gc<__il::Il2CppObject>,
            pub m_Count: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+Playables+PlayableSystems+DataPlayableOutputList+DataPlayableOutputEnumerator")]
            pub DataPlayableOutputEnumerator = crate::UnityEngine::Playables::PlayableSystems_DataPlayableOutputList_DataPlayableOutputEnumerator;
        }
        methods {
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::Playables::DataPlayableOutput>>;
            ctor fn New(outputs: __il::Gc<__il::Il2CppObject>, count: i32);
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(outputs: __il::Gc<__il::Il2CppObject>, count: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> crate::UnityEngine::Playables::DataPlayableOutput;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Playables+PlayableSystems+DataPlayableOutputList+DataPlayableOutputEnumerator"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableSystems/DataPlayableOutputList/DataPlayableOutputEnumerator", feature = "UnityEngine+Playables+PlayableSystems+DataPlayableOutputList+DataPlayableOutputEnumerator")]
    class PlayableSystems_DataPlayableOutputList_DataPlayableOutputEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::UnityEngine::Playables::DataPlayableOutput>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub m_List: __il::Gc<crate::UnityEngine::Playables::PlayableSystems_DataPlayableOutputList>,
            pub m_Index: i32,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            ctor fn New(list: __il::Gc<crate::UnityEngine::Playables::PlayableSystems_DataPlayableOutputList>);
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(list: __il::Gc<crate::UnityEngine::Playables::PlayableSystems_DataPlayableOutputList>) = ".ctor";
            inst fn get_Current() -> crate::UnityEngine::Playables::DataPlayableOutput;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableSystems+PlayableSystemDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableSystems/PlayableSystemDelegate", feature = "UnityEngine+Playables+PlayableSystems+PlayableSystemDelegate")]
    class PlayableSystems_PlayableSystemDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(outputs: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::UnityEngine::Playables::DataPlayableOutput>>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Playables+PlayableSystems+PlayableSystemStage")]
cordl_type! {
    #[il2cpp("UnityEngine.Playables", "PlayableSystems/PlayableSystemStage")]
    enum PlayableSystems_PlayableSystemStage: u16 {
        AnimationBegin = 3u16,
        AnimationEnd = 4u16,
        FixedUpdate = 0u16,
        FixedUpdatePostPhysics = 1u16,
        LateUpdate = 5u16,
        Render = 6u16,
        Update = 2u16,
    }
}
