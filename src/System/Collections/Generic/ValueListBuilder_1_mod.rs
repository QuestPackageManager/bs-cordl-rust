use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+ValueListBuilder_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "ValueListBuilder`1", feature = "System+Collections+Generic+ValueListBuilder_1")]
    struct ValueListBuilder_1<T> {
        fields {
            pub _span: crate::System::Span_1<T>,
            pub _arrayFromPool: __il::Gc<__il::Il2CppArray<T>>,
            pub _pos: i32,
        }
        methods {
            inst fn Append(item: T);
            inst fn AsSpan() -> crate::System::ReadOnlySpan_1<T>;
            inst fn Dispose();
            inst fn Grow();
            inst fn _ctor(initialSpan: crate::System::Span_1<T>) = ".ctor";
            inst fn get_Length() -> i32;
        }
    }
}
