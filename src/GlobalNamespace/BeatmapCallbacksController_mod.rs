use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCallbacksController")]
cordl_type! {
    #[il2cpp("", "BeatmapCallbacksController", feature = "BeatmapCallbacksController")]
    class BeatmapCallbacksController: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub willStartProcessingCallbacksThisFrameEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub didProcessAllCallbacksThisFrameEvent: __il::Gc<crate::System::Action>,
            pub _callbacksInTimes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<f32, __il::Gc<crate::GlobalNamespace::CallbacksInTime>>>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _callCallbacksBehavior: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController_ICallCallbacksBehavior>,
            pub _startFilterTime: f32,
            pub _prevSongTime: f32,
            pub _songTime: f32,
            pub _sendCallbacksOnBeatmapDataChangeChange: bool,
            pub _processingCallbacks: bool,
        }
        types {
            #[cfg(feature = "BeatmapCallbacksController+CallCallbacksBehavior")]
            pub CallCallbacksBehavior = crate::GlobalNamespace::BeatmapCallbacksController_CallCallbacksBehavior;
            #[cfg(feature = "BeatmapCallbacksController+CallCallbacksBehaviorWithLastState")]
            pub CallCallbacksBehaviorWithLastState = crate::GlobalNamespace::BeatmapCallbacksController_CallCallbacksBehaviorWithLastState;
            #[cfg(feature = "BeatmapCallbacksController+ICallCallbacksBehavior")]
            ICallCallbacksBehavior = crate::GlobalNamespace::BeatmapCallbacksController_ICallCallbacksBehavior;
            #[cfg(feature = "BeatmapCallbacksController+InitData")]
            pub InitData = crate::GlobalNamespace::BeatmapCallbacksController_InitData;
        }
        methods {
            inst fn AddBeatmapCallback_BeatmapDataCallback_1_1<T>(callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper> = "AddBeatmapCallback";
            inst fn AddBeatmapCallback_BeatmapDataCallback_1_Il2CppArray2<T>(callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>, beatmapDataSubtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper> = "AddBeatmapCallback";
            inst fn AddBeatmapCallback_f32_BeatmapDataCallback_1_0<T>(aheadTime: f32, callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper> = "AddBeatmapCallback";
            inst fn AddBeatmapCallback_f32_BeatmapDataCallback_1_Il2CppArray3<T>(aheadTime: f32, callback: __il::Gc<crate::GlobalNamespace::BeatmapDataCallback_1<T>>, beatmapDataSubtypeIdentifiers: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper> = "AddBeatmapCallback";
            inst fn Dispose();
            inst fn HandleBeatmapEventDataWasInserted(beatmapEventData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>, node: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn HandleBeatmapEventDataWasRemoved(beatmapEventData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn HandleBeatmapEventDataWillBeRemoved(beatmapEventDataToRemove: __il::Gc<crate::GlobalNamespace::BeatmapEventData>, nodeToRemove: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn ManualUpdate(songTime: f32);
            ctor fn New(initData: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController_InitData>);
            inst fn RemoveBeatmapCallback(callbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>);
            inst fn ReplayState();
            inst fn TriggerBeatmapEvent(beatmapEventData: __il::Gc<crate::GlobalNamespace::BeatmapEventData>);
            inst fn _ctor(initData: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController_InitData>) = ".ctor";
            inst fn add_didProcessAllCallbacksThisFrameEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_willStartProcessingCallbacksThisFrameEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn get_sendCallbacksOnBeatmapDataChange() -> bool;
            inst fn get_songTime() -> f32;
            inst fn remove_didProcessAllCallbacksThisFrameEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_willStartProcessingCallbacksThisFrameEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn set_sendCallbacksOnBeatmapDataChange(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapCallbacksController+CallCallbacksBehavior")]
cordl_type! {
    #[il2cpp("", "BeatmapCallbacksController/CallCallbacksBehavior", feature = "BeatmapCallbacksController+CallCallbacksBehavior")]
    class BeatmapCallbacksController_CallCallbacksBehavior: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::BeatmapCallbacksController_ICallCallbacksBehavior,
        }
        methods {
            inst fn CallCallbacks(callbacksInTime: __il::Gc<crate::GlobalNamespace::CallbacksInTime>, beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>);
            ctor fn New();
            inst fn Replay(callbacksInTimes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<f32, __il::Gc<crate::GlobalNamespace::CallbacksInTime>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapCallbacksController+CallCallbacksBehaviorWithLastState")]
cordl_type! {
    #[il2cpp("", "BeatmapCallbacksController/CallCallbacksBehaviorWithLastState", feature = "BeatmapCallbacksController+CallCallbacksBehaviorWithLastState")]
    class BeatmapCallbacksController_CallCallbacksBehaviorWithLastState: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::BeatmapCallbacksController_ICallCallbacksBehavior,
        }
        fields {
            pub _replayState: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, i32>, __il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
        }
        methods {
            inst fn CallCallbacks(callbacksInTime: __il::Gc<crate::GlobalNamespace::CallbacksInTime>, beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>);
            ctor fn New();
            inst fn Replay(callbacksInTimes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<f32, __il::Gc<crate::GlobalNamespace::CallbacksInTime>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapCallbacksController+ICallCallbacksBehavior")]
cordl_type! {
    #[il2cpp("", "BeatmapCallbacksController/ICallCallbacksBehavior", feature = "BeatmapCallbacksController+ICallCallbacksBehavior")]
    interface BeatmapCallbacksController_ICallCallbacksBehavior, contract = BeatmapCallbacksController_ICallCallbacksBehavior_Methods {
        methods {
            virtual(0) fn CallCallbacks(callbacksInTime: __il::Gc<crate::GlobalNamespace::CallbacksInTime>, beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>);
            virtual(1) fn Replay(callbacksInTimes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<f32, __il::Gc<crate::GlobalNamespace::CallbacksInTime>>>);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapCallbacksController+InitData")]
cordl_type! {
    #[il2cpp("", "BeatmapCallbacksController/InitData", feature = "BeatmapCallbacksController+InitData")]
    class BeatmapCallbacksController_InitData: __il::Il2CppObject {
        fields {
            pub beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub startFilterTime: f32,
            pub shouldKeepReplayState: bool,
        }
        methods {
            ctor fn New(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, startFilterTime: f32, shouldKeepReplayState: bool);
            inst fn _ctor(beatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, startFilterTime: f32, shouldKeepReplayState: bool) = ".ctor";
        }
    }
}
