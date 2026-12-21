use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Priority_Queue+SimplePriorityQueue_1")]
cordl_type! {
    #[il2cpp("Priority_Queue", "SimplePriorityQueue`1", feature = "Priority_Queue+SimplePriorityQueue_1")]
    class SimplePriorityQueue_1<TItem>: crate::Priority_Queue::SimplePriorityQueue_2<TItem, f32> {
        methods {
            ctor fn New_0();
            ctor fn New_Comparison_1_2(comparer: __il::Gc<crate::System::Comparison_1<f32>>);
            ctor fn New_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<f32>>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Comparison_1_2(comparer: __il::Gc<crate::System::Comparison_1<f32>>) = ".ctor";
            inst fn _ctor_IComparer_1_1(comparer: __il::Gc<crate::System::Collections::Generic::IComparer_1<f32>>) = ".ctor";
        }
    }
}
