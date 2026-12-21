use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UndoRedoBuffer_1")]
cordl_type! {
    #[il2cpp("", "UndoRedoBuffer`1", feature = "UndoRedoBuffer_1")]
    class UndoRedoBuffer_1<T>: __il::Il2CppObject {
        fields {
            pub _data: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
            pub _capacity: i32,
            pub _cursor: i32,
        }
        methods {
            inst fn Add(item: T);
            inst fn Clear();
            ctor fn New(capacity: i32);
            inst fn Redo() -> T;
            inst fn Undo() -> T;
            inst fn _ctor(capacity: i32) = ".ctor";
        }
    }
}
