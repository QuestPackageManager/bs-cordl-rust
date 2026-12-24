use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+MemberDescriptor")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "MemberDescriptor", feature = "System+ComponentModel+MemberDescriptor")]
    class MemberDescriptor: __il::Il2CppObject, contract = MemberDescriptor_Methods {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub displayName: __il::Gc<__il::Il2CppString>,
            pub nameHash: i32,
            pub attributeCollection: __il::Gc<crate::System::ComponentModel::AttributeCollection>,
            pub attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>,
            pub originalAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>,
            pub attributesFiltered: bool,
            pub attributesFilled: bool,
            pub metadataVersion: i32,
            pub category: __il::Gc<__il::Il2CppString>,
            pub description: __il::Gc<__il::Il2CppString>,
            pub lockCookie: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn CheckAttributesValid();
            virtual(10) fn CreateAttributeCollection() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(11) fn FillAttributes(attributeList: __il::Gc<crate::System::Collections::IList>);
            inst fn FilterAttributesIfNeeded();
            static fn FindMethod_Type_Il2CppString_Il2CppArray_Type0(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, returnType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo> = "FindMethod";
            static fn FindMethod__cordl_bool1(componentClass: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>, returnType: __il::Gc<crate::System::Type>, publicOnly: bool) -> __il::Gc<crate::System::Reflection::MethodInfo> = "FindMethod";
            virtual(2) fn GetHashCode() -> i32;
            virtual(12) fn GetInvocationTarget(_cordl_type: __il::Gc<crate::System::Type>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetSite(component: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::ComponentModel::ISite>;
            ctor fn New_Il2CppString0(name: __il::Gc<__il::Il2CppString>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            ctor fn New_MemberDescriptor1(oldMemberDescriptor: __il::Gc<crate::System::ComponentModel::MemberDescriptor>, newAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
            inst fn _ctor_Il2CppString0(name: __il::Gc<__il::Il2CppString>, attributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            inst fn _ctor_MemberDescriptor1(oldMemberDescriptor: __il::Gc<crate::System::ComponentModel::MemberDescriptor>, newAttributes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>) = ".ctor";
            virtual(4) fn get_AttributeArray() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>;
            virtual(6) fn get_Attributes() -> __il::Gc<crate::System::ComponentModel::AttributeCollection>;
            virtual(9) fn get_DisplayName() -> __il::Gc<__il::Il2CppString>;
            virtual(7) fn get_Name() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_NameHashCode() -> i32;
            virtual(5) fn set_AttributeArray(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Attribute>>>);
        }
    }
}
