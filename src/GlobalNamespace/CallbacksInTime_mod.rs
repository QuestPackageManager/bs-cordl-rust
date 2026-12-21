use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CallbacksInTime")]
cordl_type! {
    #[il2cpp("", "CallbacksInTime", feature = "CallbacksInTime")]
    class CallbacksInTime: __il::Il2CppObject {
        fields {
            pub lastProcessedNode: __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
            pub aheadTime: f32,
            pub beatmapEventDataForCallbacksAfterNodeRemoval: __il::Gc<crate::GlobalNamespace::BeatmapEventData>,
            pub _callbacksWithSubtypeIdentifier: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, i32>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>>>>>,
            pub _callbacks: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Type>, __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>>>>>,
        }
        methods {
            inst fn AddCallback(callbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>);
            inst fn CallCallbacks_BeatmapDataItem0(beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) = "CallCallbacks";
            inst fn CallCallbacks_Type_BeatmapDataItem1(beatmapEventDataType: __il::Gc<crate::System::Type>, beatmapDataItem: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) = "CallCallbacks";
            ctor fn New(aheadTime: f32);
            inst fn RemoveCallback(callbackWrapper: __il::Gc<crate::GlobalNamespace::BeatmapDataCallbackWrapper>);
            inst fn _ctor(aheadTime: f32) = ".ctor";
            inst fn get_isEmpty() -> bool;
        }
    }
}
