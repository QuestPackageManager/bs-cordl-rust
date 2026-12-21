use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapObjectsInTimeRowProcessor")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectsInTimeRowProcessor", feature = "BeatmapObjectsInTimeRowProcessor")]
    class BeatmapObjectsInTimeRowProcessor: __il::Il2CppObject {
        fields {
            pub _currentTimeSliceColorNotes: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::NoteData>>>,
            pub _currentTimeSliceAllNotesAndSliders: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
            pub _currentTimeSliceNotesByColorType: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::ColorType, __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::NoteData>>>>>,
            pub _unprocessedSliderTails: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::SliderData>>>,
            pub _notesInColumnsReusableProcessingListOfLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::NoteData>>>>>,
            pub _numberOfLines: i32,
        }
        consts {
            kMaxNotesAlignmentAngle: f32 = 40f32;
            kTimeRowEpsilon: f32 = 0.001f32;
        }
        types {
            #[cfg(feature = "BeatmapObjectsInTimeRowProcessor+SliderTailData")]
            pub SliderTailData = crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_SliderTailData;
            #[cfg(feature = "BeatmapObjectsInTimeRowProcessor+TimeSliceContainer_1")]
            pub TimeSliceContainer_1<T> = crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>;
        }
        methods {
            inst fn HandleCurrentNewTimeSliceAllNotesAndSlidersDidStartNewTimeSlice(allObjectsTimeSlice: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>);
            inst fn HandleCurrentTimeSliceAllNotesAndSlidersDidFinishTimeSlice(allObjectsTimeSlice: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>, nextTimeSliceTime: f32);
            inst fn HandleCurrentTimeSliceColorNotesDidAddItem(timeSliceContainer: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::NoteData>>>, noteData: __il::Gc<crate::GlobalNamespace::NoteData>);
            inst fn HandleCurrentTimeSliceColorNotesDidFinishTimeSlice(currentTimeSlice: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::NoteData>>>, nextTimeSliceTime: f32);
            inst fn HandlePerColorTypeTimeSliceContainerDidFinishTimeSlice(timeSliceContainer: __il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<__il::Gc<crate::GlobalNamespace::NoteData>>>, nextTimeSliceTime: f32);
            ctor fn New(numberOfLines: i32);
            inst fn ProcessAllRemainingData();
            inst fn ProcessNote(noteData: __il::Gc<crate::GlobalNamespace::NoteData>);
            inst fn ProcessSlider(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>);
            static fn SliderHeadPositionOverlapsWithBurstTail(slider: __il::Gc<crate::GlobalNamespace::SliderData>, sliderTail: __il::Gc<crate::GlobalNamespace::SliderData>) -> bool;
            static fn SliderHeadPositionOverlapsWithNote(slider: __il::Gc<crate::GlobalNamespace::SliderData>, note: __il::Gc<crate::GlobalNamespace::NoteData>) -> bool;
            static fn SliderHeadPositionOverlapsWithSliderTail(headSlider: __il::Gc<crate::GlobalNamespace::SliderData>, tailSlider: __il::Gc<crate::GlobalNamespace::SliderData>) -> bool;
            static fn SliderTailPositionOverlapsWithNote(slider: __il::Gc<crate::GlobalNamespace::SliderData>, note: __il::Gc<crate::GlobalNamespace::NoteData>) -> bool;
            inst fn _ctor(numberOfLines: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectsInTimeRowProcessor+SliderTailData")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectsInTimeRowProcessor/SliderTailData", feature = "BeatmapObjectsInTimeRowProcessor+SliderTailData")]
    class BeatmapObjectsInTimeRowProcessor_SliderTailData: crate::GlobalNamespace::BeatmapDataItem {
        fields {
            pub slider: __il::Gc<crate::GlobalNamespace::SliderData>,
        }
        methods {
            virtual(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            ctor fn New(slider: __il::Gc<crate::GlobalNamespace::SliderData>);
            inst fn _ctor(slider: __il::Gc<crate::GlobalNamespace::SliderData>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapObjectsInTimeRowProcessor+TimeSliceContainer_1")]
cordl_type! {
    #[il2cpp("", "BeatmapObjectsInTimeRowProcessor/TimeSliceContainer`1", feature = "BeatmapObjectsInTimeRowProcessor+TimeSliceContainer_1")]
    class BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>: __il::Il2CppObject {
        fields {
            pub _time_k__BackingField: f32,
            pub _previousTimeSliceTime_k__BackingField: f32,
            pub didFinishTimeSliceEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>, f32>>,
            pub didStartNewTimeSliceEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>>>,
            pub didAddItemEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>, T>>,
            pub _items: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        }
        methods {
            inst fn Add(item: T);
            inst fn AddWithoutNotifications(item: T);
            inst fn FinishTimeSlice(nextTimeSliceTime: f32);
            ctor fn New(capacity: i32);
            inst fn StartNewTimeSlice(newSliceTime: f32);
            inst fn _ctor(capacity: i32) = ".ctor";
            inst fn add_didAddItemEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>, T>>);
            inst fn add_didFinishTimeSliceEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>, f32>>);
            inst fn add_didStartNewTimeSliceEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>>>);
            inst fn get_items() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>;
            inst fn get_previousTimeSliceTime() -> f32;
            inst fn get_time() -> f32;
            inst fn remove_didAddItemEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>, T>>);
            inst fn remove_didFinishTimeSliceEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>, f32>>);
            inst fn remove_didStartNewTimeSliceEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectsInTimeRowProcessor_TimeSliceContainer_1<T>>>>);
            inst fn set_previousTimeSliceTime(value: f32);
            inst fn set_time(value: f32);
        }
    }
}
