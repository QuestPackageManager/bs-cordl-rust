use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ExceptionFilter")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ExceptionFilter", feature = "System+Linq+Expressions+Interpreter+ExceptionFilter")]
    class ExceptionFilter: __il::Il2CppObject {
        fields {
            pub LabelIndex: i32,
            pub StartIndex: i32,
            pub EndIndex: i32,
        }
        methods {
            ctor fn New(labelIndex: i32, start: i32, end: i32);
            inst fn _ctor(labelIndex: i32, start: i32, end: i32) = ".ctor";
        }
    }
}
