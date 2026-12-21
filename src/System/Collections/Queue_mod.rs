use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Queue")]
cordl_type! {
    #[il2cpp("System.Collections", "Queue", feature = "System+Collections+Queue")]
    class Queue: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
        }
        fields {
            pub _array: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _head: i32,
            pub _tail: i32,
            pub _size: i32,
            pub _growFactor: i32,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+Queue+QueueDebugView")]
            pub QueueDebugView = crate::System::Collections::Queue_QueueDebugView;
            #[cfg(feature = "System+Collections+Queue+QueueEnumerator")]
            pub QueueEnumerator = crate::System::Collections::Queue_QueueEnumerator;
        }
        methods {
            virtual(11) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(14) fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            virtual(17) fn Dequeue() -> __il::Gc<__il::Il2CppObject>;
            virtual(15) fn Enqueue(obj: __il::Gc<__il::Il2CppObject>);
            inst fn GetElement(i: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(16) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_0();
            ctor fn New_ICollection3(col: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New_i32_1(capacity: i32);
            ctor fn New_i32_f32_2(capacity: i32, growFactor: f32);
            virtual(18) fn Peek() -> __il::Gc<__il::Il2CppObject>;
            inst fn SetCapacity(capacity: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ICollection3(col: __il::Gc<crate::System::Collections::ICollection>) = ".ctor";
            inst fn _ctor_i32_1(capacity: i32) = ".ctor";
            inst fn _ctor_i32_f32_2(capacity: i32, growFactor: f32) = ".ctor";
            virtual(10) fn get_Count() -> i32;
            virtual(12) fn get_IsSynchronized() -> bool;
            virtual(13) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+Queue+QueueDebugView")]
cordl_type! {
    #[il2cpp("System.Collections", "Queue/QueueDebugView", feature = "System+Collections+Queue+QueueDebugView")]
    class Queue_QueueDebugView: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_System+Collections+Queue+QueueEnumerator")]
cordl_type! {
    #[il2cpp("System.Collections", "Queue/QueueEnumerator", feature = "System+Collections+Queue+QueueEnumerator")]
    class Queue_QueueEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub _q: __il::Gc<crate::System::Collections::Queue>,
            pub _index: i32,
            pub _version: i32,
            pub _currentElement: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn MoveNext() -> bool;
            ctor fn New(q: __il::Gc<crate::System::Collections::Queue>);
            virtual(10) fn Reset();
            inst fn _ctor(q: __il::Gc<crate::System::Collections::Queue>) = ".ctor";
            virtual(9) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
