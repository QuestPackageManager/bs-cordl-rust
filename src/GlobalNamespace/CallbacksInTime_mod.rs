use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CallbacksInTime")]
cordl_type! {
    #[il2cpp("", "CallbacksInTime", feature = "CallbacksInTime")]
    class CallbacksInTime: __il::Il2CppObject {
        fields {
            pub lastProcessedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
            pub aheadTime: f32,
            pub beatmapEventDataForCallbacksAfterNodeRemoval: __il::Gc<crate::GlobalNamespace::BeatmapEventData>,
            pub _callbacksWithSubtypeIdentifier: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>>>>>>>,
            pub _callbacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>>>>>,
            pub _hasSubtypeCallbacks: bool,
            pub _hasCallbacks: bool,
        }
        methods {
            inst fn AddCallback(callbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>);
            inst fn CallCallbacks_BeatmapDataItem0(beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) = "CallCallbacks";
            inst fn CallCallbacks_i32_BeatmapDataItem1(typeId: i32, beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) = "CallCallbacks";
            static fn EnsureCapacity<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>, index: i32);
            ctor fn New(aheadTime: f32);
            inst fn RemoveCallback(callbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>);
            inst fn UpdateHasCallbacks();
            inst fn UpdateHasSubtypeCallbacks();
            inst fn _ctor(aheadTime: f32) = ".ctor";
            inst fn get_isEmpty() -> bool;
        }
    }
}
