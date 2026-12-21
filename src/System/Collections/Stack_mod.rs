use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Stack")]
cordl_type! {
    #[il2cpp("System.Collections", "Stack", feature = "System+Collections+Stack")]
    class Stack: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _size: i32,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Stack+StackDebugView")]
            pub StackDebugView = crate::System::Collections::Stack_StackDebugView;
            #[cfg(feature = "System+Collections+Stack+StackEnumerator")]
            pub StackEnumerator = crate::System::Collections::Stack_StackEnumerator;
        }
        methods {
            virtual(13) fn Clear();
            virtual(14) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(16) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_0();
            ctor fn New_i32_1(initialCapacity: i32);
            virtual(17) fn Peek() -> __il::Gc<__il::Il2CppObject>;
            virtual(18) fn Pop() -> __il::Gc<__il::Il2CppObject>;
            virtual(19) fn Push(obj: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_i32_1(initialCapacity: i32) = ".ctor";
            virtual(10) fn get_Count() -> i32;
            virtual(11) fn get_IsSynchronized() -> bool;
            virtual(12) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Stack+StackDebugView")]
cordl_type! {
    #[il2cpp("System.Collections", "Stack/StackDebugView", feature = "System+Collections+Stack+StackDebugView")]
    class Stack_StackDebugView: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Collections+Stack+StackEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "Stack/StackEnumerator", feature = "System+Collections+Stack+StackEnumerator")]
    class Stack_StackEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub _stack: __il::Gc<crate::System::Collections::Stack>,
            pub _index: i32,
            pub _version: i32,
            pub _currentElement: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn MoveNext() -> bool;
            ctor fn New(stack: __il::Gc<crate::System::Collections::Stack>);
            virtual(10) fn Reset();
            inst fn _ctor(stack: __il::Gc<crate::System::Collections::Stack>) = ".ctor";
            virtual(9) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
