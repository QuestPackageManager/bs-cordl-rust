use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FixedSizeQueue_1")]
cordl_type! {
    #[il2cpp("", "FixedSizeQueue`1", feature = "FixedSizeQueue_1")]
    class FixedSizeQueue_1<T>: __il::Il2CppObject {
        fields {
            pub _data: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _queueSize: i32,
        }
        methods {
            inst fn Add(item: T);
            ctor fn New_List_1_i32_1(data: __il::Gc<crate::System::Collections::Generic::List_1<T>>, queueSize: i32);
            ctor fn New_i32_0(queueSize: i32);
            inst fn _ctor_List_1_i32_1(data: __il::Gc<crate::System::Collections::Generic::List_1<T>>, queueSize: i32) = ".ctor";
            inst fn _ctor_i32_0(queueSize: i32) = ".ctor";
            inst fn get_data() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<T>>;
        }
    }
}
