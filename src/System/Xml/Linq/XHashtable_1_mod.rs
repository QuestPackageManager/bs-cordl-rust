use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Linq+XHashtable_1")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XHashtable`1", feature = "System+Xml+Linq+XHashtable_1")]
    class XHashtable_1<TValue>: __il::Il2CppObject {
        fields {
            pub _state: __il::Gc<crate::System::Xml::Linq::XHashtable_1_XHashtableState<TValue>>,
        }
        types {
            #[cfg(feature = "System+Xml+Linq+XHashtable_1+ExtractKeyDelegate")]
            pub ExtractKeyDelegate = crate::System::Xml::Linq::XHashtable_1_ExtractKeyDelegate<TValue>;
            #[cfg(feature = "System+Xml+Linq+XHashtable_1+XHashtableState")]
            pub XHashtableState = crate::System::Xml::Linq::XHashtable_1_XHashtableState<TValue>;
        }
        methods {
            inst fn Add(value: TValue) -> TValue;
            ctor fn New(extractKey: __il::Gc<crate::System::Xml::Linq::XHashtable_1_ExtractKeyDelegate<TValue>>, capacity: i32);
            inst fn TryGetValue(key: __il::Gc<__il::Il2CppString>, index: i32, count: i32, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(extractKey: __il::Gc<crate::System::Xml::Linq::XHashtable_1_ExtractKeyDelegate<TValue>>, capacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Linq+XHashtable_1+ExtractKeyDelegate")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XHashtable`1/ExtractKeyDelegate", feature = "System+Xml+Linq+XHashtable_1+ExtractKeyDelegate")]
    class XHashtable_1_ExtractKeyDelegate<TValue>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(value: TValue) -> __il::Gc<__il::Il2CppString>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Linq+XHashtable_1+XHashtableState")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XHashtable`1/XHashtableState", feature = "System+Xml+Linq+XHashtable_1+XHashtableState")]
    class XHashtable_1_XHashtableState<TValue>: __il::Il2CppObject {
        fields {
            pub _buckets: __il::Gc<__il::Il2CppArray<i32>>,
            pub _entries: __il::Gc<__il::Il2CppArray<crate::System::Xml::Linq::XHashtable_1_XHashtableState_Entry<TValue>>>,
            pub _numEntries: i32,
            pub _extractKey: __il::Gc<crate::System::Xml::Linq::XHashtable_1_ExtractKeyDelegate<TValue>>,
        }
        types {
            #[cfg(feature = "System+Xml+Linq+XHashtable_1+XHashtableState+Entry")]
            pub Entry = crate::System::Xml::Linq::XHashtable_1_XHashtableState_Entry<TValue>;
        }
        methods {
            static fn ComputeHashCode(key: __il::Gc<__il::Il2CppString>, index: i32, count: i32) -> i32;
            inst fn FindEntry(hashCode: i32, key: __il::Gc<__il::Il2CppString>, index: i32, count: i32, entryIndex: __il::ByRefMut<i32>) -> bool;
            ctor fn New(extractKey: __il::Gc<crate::System::Xml::Linq::XHashtable_1_ExtractKeyDelegate<TValue>>, capacity: i32);
            inst fn Resize() -> __il::Gc<crate::System::Xml::Linq::XHashtable_1_XHashtableState<TValue>>;
            inst fn TryAdd(value: TValue, newValue: __il::ByRefMut<TValue>) -> bool;
            inst fn TryGetValue(key: __il::Gc<__il::Il2CppString>, index: i32, count: i32, value: __il::ByRefMut<TValue>) -> bool;
            inst fn _ctor(extractKey: __il::Gc<crate::System::Xml::Linq::XHashtable_1_ExtractKeyDelegate<TValue>>, capacity: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Linq+XHashtable_1+XHashtableState+Entry")]
cordl_type! {
    #[il2cpp("System.Xml.Linq", "XHashtable`1/XHashtableState/Entry", feature = "System+Xml+Linq+XHashtable_1+XHashtableState+Entry")]
    struct XHashtable_1_XHashtableState_Entry<TValue> {
        fields {
            pub Value: TValue,
            pub HashCode: i32,
            pub Next: i32,
        }
    }
}
