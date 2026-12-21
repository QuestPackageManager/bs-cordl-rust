use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryWriterSession")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryWriterSession", feature = "System+Xml+XmlBinaryWriterSession")]
    class XmlBinaryWriterSession: __il::Il2CppObject {
        fields {
            pub strings: __il::Gc<crate::System::Xml::XmlBinaryWriterSession_PriorityDictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub maps: __il::Gc<crate::System::Xml::XmlBinaryWriterSession_PriorityDictionary_2<__il::Gc<crate::System::Xml::IXmlDictionary>, __il::Gc<crate::System::Xml::XmlBinaryWriterSession_IntArray>>>,
            pub nextKey: i32,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBinaryWriterSession+IntArray")]
            pub IntArray = crate::System::Xml::XmlBinaryWriterSession_IntArray;
            #[cfg(feature = "System+Xml+XmlBinaryWriterSession+PriorityDictionary_2")]
            pub PriorityDictionary_2<K, V> = crate::System::Xml::XmlBinaryWriterSession_PriorityDictionary_2<K, V>;
        }
        methods {
            inst fn Add(s: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn AddKeys(dictionary: __il::Gc<crate::System::Xml::IXmlDictionary>, minCount: i32) -> __il::Gc<crate::System::Xml::XmlBinaryWriterSession_IntArray>;
            virtual(4) fn TryAdd(value: __il::Gc<crate::System::Xml::XmlDictionaryString>, key: __il::ByRefMut<i32>) -> bool;
            inst fn TryLookup(s: __il::Gc<crate::System::Xml::XmlDictionaryString>, key: __il::ByRefMut<i32>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryWriterSession+IntArray")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryWriterSession/IntArray", feature = "System+Xml+XmlBinaryWriterSession+IntArray")]
    class XmlBinaryWriterSession_IntArray: __il::Il2CppObject {
        fields {
            pub array: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New(_cordl_size: i32);
            inst fn _ctor(_cordl_size: i32) = ".ctor";
            inst fn get_Item(index: i32) -> i32;
            inst fn set_Item(index: i32, value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryWriterSession+PriorityDictionary_2")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryWriterSession/PriorityDictionary`2", feature = "System+Xml+XmlBinaryWriterSession+PriorityDictionary_2")]
    class XmlBinaryWriterSession_PriorityDictionary_2<K, V>: __il::Il2CppObject {
        fields {
            pub dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<K, V>>,
            pub list: __il::Gc<__il::Il2CppArray<crate::System::Xml::XmlBinaryWriterSession_PriorityDictionary_2_Entry<K, V>>>,
            pub listCount: i32,
            pub now: i32,
        }
        types {
            #[cfg(feature = "System+Xml+XmlBinaryWriterSession+PriorityDictionary_2+Entry")]
            pub Entry = crate::System::Xml::XmlBinaryWriterSession_PriorityDictionary_2_Entry<K, V>;
        }
        methods {
            inst fn Add(key: K, value: V);
            inst fn DecreaseAll();
            inst fn TryGetValue(key: K, value: __il::ByRefMut<V>) -> bool;
            inst fn get_Now() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+XmlBinaryWriterSession+PriorityDictionary_2+Entry")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlBinaryWriterSession/PriorityDictionary`2/Entry", feature = "System+Xml+XmlBinaryWriterSession+PriorityDictionary_2+Entry")]
    struct XmlBinaryWriterSession_PriorityDictionary_2_Entry<K, V> {
        fields {
            pub Key: K,
            pub Value: V,
            pub Time: i32,
        }
    }
}
