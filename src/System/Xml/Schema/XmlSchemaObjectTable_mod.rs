use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectTable")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectTable", feature = "System+Xml+Schema+XmlSchemaObjectTable")]
    class XmlSchemaObjectTable: __il::Il2CppObject {
        fields {
            pub table: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Xml::XmlQualifiedName>, __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>>>,
            pub entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>,
        }
        types {
            #[cfg(feature = "System+Xml+Schema+XmlSchemaObjectTable+EnumeratorType")]
            pub EnumeratorType = crate::System::Xml::Schema::XmlSchemaObjectTable_EnumeratorType;
            #[cfg(feature = "System+Xml+Schema+XmlSchemaObjectTable+ValuesCollection")]
            pub ValuesCollection = crate::System::Xml::Schema::XmlSchemaObjectTable_ValuesCollection;
            #[cfg(feature = "System+Xml+Schema+XmlSchemaObjectTable+XSODictionaryEnumerator")]
            pub XSODictionaryEnumerator = crate::System::Xml::Schema::XmlSchemaObjectTable_XSODictionaryEnumerator;
            #[cfg(feature = "System+Xml+Schema+XmlSchemaObjectTable+XSOEnumerator")]
            pub XSOEnumerator = crate::System::Xml::Schema::XmlSchemaObjectTable_XSOEnumerator;
            #[cfg(feature = "System+Xml+Schema+XmlSchemaObjectTable+XmlSchemaObjectEntry")]
            pub XmlSchemaObjectEntry = crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry;
        }
        methods {
            inst fn Add(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn Clear();
            inst fn Contains(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> bool;
            inst fn FindIndexByValue(xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IDictionaryEnumerator>;
            inst fn Insert(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            ctor fn New();
            inst fn Remove(name: __il::Gc<crate::System::Xml::XmlQualifiedName>);
            inst fn Replace(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_Item(name: __il::Gc<crate::System::Xml::XmlQualifiedName>) -> __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>;
            inst fn get_Values() -> __il::Gc<crate::System::Collections::ICollection>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectTable+EnumeratorType")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectTable/EnumeratorType")]
    enum XmlSchemaObjectTable_EnumeratorType: i32 {
        DictionaryEntry = 2i32,
        Keys = 0i32,
        Values = 1i32,
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectTable+ValuesCollection")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectTable/ValuesCollection", feature = "System+Xml+Schema+XmlSchemaObjectTable+ValuesCollection")]
    class XmlSchemaObjectTable_ValuesCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>,
            pub _cordl_size: i32,
        }
        methods {
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>, _cordl_size: i32);
            inst fn _ctor(entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>, _cordl_size: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectTable+XSODictionaryEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectTable/XSODictionaryEnumerator", feature = "System+Xml+Schema+XmlSchemaObjectTable+XSODictionaryEnumerator")]
    class XmlSchemaObjectTable_XSODictionaryEnumerator: crate::System::Xml::Schema::XmlSchemaObjectTable_XSOEnumerator {
        implements {
            crate::System::Collections::IDictionaryEnumerator,
            crate::System::Collections::IEnumerator,
        }
        methods {
            ctor fn New(entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>, _cordl_size: i32, enumType: crate::System::Xml::Schema::XmlSchemaObjectTable_EnumeratorType);
            inst fn _ctor(entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>, _cordl_size: i32, enumType: crate::System::Xml::Schema::XmlSchemaObjectTable_EnumeratorType) = ".ctor";
            inst fn get_Entry() -> crate::System::Collections::DictionaryEntry;
            inst fn get_Key() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_Value() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectTable+XSOEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectTable/XSOEnumerator", feature = "System+Xml+Schema+XmlSchemaObjectTable+XSOEnumerator")]
    class XmlSchemaObjectTable_XSOEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>,
            pub enumType: crate::System::Xml::Schema::XmlSchemaObjectTable_EnumeratorType,
            pub currentIndex: i32,
            pub _cordl_size: i32,
            pub currentKey: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub currentValue: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>, _cordl_size: i32, enumType: crate::System::Xml::Schema::XmlSchemaObjectTable_EnumeratorType);
            inst fn Reset();
            inst fn _ctor(entries: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::Xml::Schema::XmlSchemaObjectTable_XmlSchemaObjectEntry>>, _cordl_size: i32, enumType: crate::System::Xml::Schema::XmlSchemaObjectTable_EnumeratorType) = ".ctor";
            inst fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+Schema+XmlSchemaObjectTable+XmlSchemaObjectEntry")]
cordl_type! {
    #[il2cpp("System.Xml.Schema", "XmlSchemaObjectTable/XmlSchemaObjectEntry", feature = "System+Xml+Schema+XmlSchemaObjectTable+XmlSchemaObjectEntry")]
    struct XmlSchemaObjectTable_XmlSchemaObjectEntry {
        fields {
            pub qname: __il::Gc<crate::System::Xml::XmlQualifiedName>,
            pub xso: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>,
        }
        methods {
            inst fn _ctor(name: __il::Gc<crate::System::Xml::XmlQualifiedName>, value: __il::Gc<crate::System::Xml::Schema::XmlSchemaObject>) = ".ctor";
        }
    }
}
