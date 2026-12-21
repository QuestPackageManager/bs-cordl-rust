use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+AttributeCollection")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "AttributeCollection", feature = "System+ComponentModel+AttributeCollection")]
    class AttributeCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub _attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>,
            pub _foundAttributeTypes: __il::Gc<__il::Il2CppArray<crate::System::ComponentModel::AttributeCollection_AttributeEntry>>,
            pub _index: i32,
        }
        types {
            #[cfg(feature = "System+ComponentModel+AttributeCollection+AttributeEntry")]
            pub AttributeEntry = crate::System::ComponentModel::AttributeCollection_AttributeEntry;
        }
        methods {
            inst fn Contains(attribute: __il::Gc<crate::System::Attribute>) -> bool;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn GetDefaultAttribute(attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Attribute>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            inst fn System_Collections_ICollection_get_Count() -> i32 = "System.Collections.ICollection.get_Count";
            inst fn System_Collections_ICollection_get_IsSynchronized() -> bool = "System.Collections.ICollection.get_IsSynchronized";
            inst fn System_Collections_ICollection_get_SyncRoot() -> __il::Gc<__il::Il2CppObject> = "System.Collections.ICollection.get_SyncRoot";
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor(attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            virtual(9) fn get_Attributes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>;
            inst fn get_Count() -> i32;
            virtual(10) fn get_Item(attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Attribute>;
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+AttributeCollection+AttributeEntry")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "AttributeCollection/AttributeEntry", feature = "System+ComponentModel+AttributeCollection+AttributeEntry")]
    struct AttributeCollection_AttributeEntry {
        fields {
            pub _cordl_type: __il::Gc<crate::System::Type>,
            pub index: i32,
        }
    }
}
