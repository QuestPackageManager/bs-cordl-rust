use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedList4096BytesDebugView_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList4096BytesDebugView`1", feature = "Unity+Collections+FixedList4096BytesDebugView_1")]
    class FixedList4096BytesDebugView_1<T>: __il::Il2CppObject {
        fields {
            pub m_List: crate::Unity::Collections::FixedList4096Bytes_1<T>,
        }
        methods {
            ctor fn New(list: crate::Unity::Collections::FixedList4096Bytes_1<T>);
            inst fn _ctor(list: crate::Unity::Collections::FixedList4096Bytes_1<T>) = ".ctor";
            inst fn get_Items() -> __il::Gc<__il::Il2CppArray<T>>;
        }
    }
}
