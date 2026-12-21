use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IntervalTree_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IntervalTree`1", feature = "UnityEngine+Timeline+IntervalTree_1")]
    class IntervalTree_1<T>: __il::Il2CppObject {
        fields {
            pub m_Entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Timeline::IntervalTree_1_Entry<T>>>,
            pub m_Nodes: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Timeline::IntervalTreeNode>>,
            pub _dirty_k__BackingField: bool,
        }
        consts {
            kCenterUnknown: i64 = 9223372036854775807i64;
            kInvalidNode: i32 = -1i32;
            kMinNodeSize: i32 = 10i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Timeline+IntervalTree_1+Entry")]
            pub Entry = crate::UnityEngine::Timeline::IntervalTree_1_Entry<T>;
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            inst fn IntersectsWith(value: i64, results: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn IntersectsWithRange(start: i64, end: i64, results: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            ctor fn New();
            inst fn Query(intervalTreeNode: crate::UnityEngine::Timeline::IntervalTreeNode, value: i64, results: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn QueryRange(intervalTreeNode: crate::UnityEngine::Timeline::IntervalTreeNode, start: i64, end: i64, results: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            inst fn Rebuild_0() = "Rebuild";
            inst fn Rebuild_i32_i32_1(start: i32, end: i32) -> i32 = "Rebuild";
            inst fn UpdateIntervals();
            inst fn _ctor() = ".ctor";
            inst fn get_dirty() -> bool;
            inst fn set_dirty(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IntervalTree_1+Entry")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IntervalTree`1/Entry", feature = "UnityEngine+Timeline+IntervalTree_1+Entry")]
    struct IntervalTree_1_Entry<T> {
        fields {
            pub intervalStart: i64,
            pub intervalEnd: i64,
            pub item: T,
        }
    }
}
