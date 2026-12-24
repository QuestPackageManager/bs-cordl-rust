use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataItem")]
cordl_type! {
    #[il2cpp("", "BeatmapDataItem", feature = "BeatmapDataItem")]
    class BeatmapDataItem: __il::Il2CppObject, contract = BeatmapDataItem_Methods {
        implements {
            crate::System::IComparable_1<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>,
        }
        fields {
            pub _time_k__BackingField: f32,
            pub _executionOrder_k__BackingField: i32,
            pub _itemTypeId_k__BackingField: i32,
            pub _baseTypeId_k__BackingField: i32,
            pub _subtypeIdentifier_k__BackingField: i32,
            pub _type_k__BackingField: crate::GlobalNamespace::BeatmapDataItem_BeatmapDataItemType,
        }
        types {
            #[cfg(feature = "BeatmapDataItem+BeatmapDataItemType")]
            pub BeatmapDataItemType = crate::GlobalNamespace::BeatmapDataItem_BeatmapDataItemType;
        }
        methods {
            inst fn CompareTo(b: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) -> i32;
            virtual(7) fn CompareToWithSameTimeAndExecutionOrder(other: __il::Gc<crate::GlobalNamespace::BeatmapDataItem>) -> i32;
            abstract(6) fn GetCopy() -> __il::Gc<crate::GlobalNamespace::BeatmapDataItem>;
            static fn GetTypeId(_cordl_type: __il::Gc<crate::System::Type>) -> i32;
            ctor fn New(_cordl_time: f32, executionOrder: i32, subtypeIdentifier: i32, _cordl_type: crate::GlobalNamespace::BeatmapDataItem_BeatmapDataItemType);
            inst fn _ctor(_cordl_time: f32, executionOrder: i32, subtypeIdentifier: i32, _cordl_type: crate::GlobalNamespace::BeatmapDataItem_BeatmapDataItemType) = ".ctor";
            inst fn get_baseTypeId() -> i32;
            inst fn get_executionOrder() -> i32;
            inst fn get_itemTypeId() -> i32;
            virtual(5) fn get_subtypeGroupIdentifier() -> i32;
            inst fn get_subtypeIdentifier() -> i32;
            inst fn get_time() -> f32;
            inst fn get_type() -> crate::GlobalNamespace::BeatmapDataItem_BeatmapDataItemType;
            static fn get_typeIdCount() -> i32;
            inst fn set_baseTypeId(value: i32);
            inst fn set_itemTypeId(value: i32);
            inst fn set_subtypeIdentifier(value: i32);
            inst fn set_time(value: f32);
            inst fn set_type(value: crate::GlobalNamespace::BeatmapDataItem_BeatmapDataItemType);
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataItem+BeatmapDataItemType")]
cordl_type! {
    #[il2cpp("", "BeatmapDataItem/BeatmapDataItemType")]
    enum BeatmapDataItem_BeatmapDataItemType: i32 {
        BeatmapEvent = 1i32,
        BeatmapObject = 0i32,
    }
}
