use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataMember")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataMember", feature = "System+Runtime+Serialization+DataMember")]
    class DataMember: __il::Il2CppObject {
        fields {
            pub helper: __il::Gc<crate::System::Runtime::Serialization::DataMember_CriticalHelper>,
        }
        types {
            #[cfg(feature = "System+Runtime+Serialization+DataMember+CriticalHelper")]
            pub CriticalHelper = crate::System::Runtime::Serialization::DataMember_CriticalHelper;
        }
        methods {
            inst fn Equals(other: __il::Gc<__il::Il2CppObject>, checkedContracts: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Runtime::Serialization::DataContractPairKey>, __il::Gc<__il::Il2CppObject>>>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) = ".ctor";
            inst fn get_ConflictingMember() -> __il::Gc<crate::System::Runtime::Serialization::DataMember>;
            inst fn get_EmitDefaultValue() -> bool;
            inst fn get_HasConflictingNameAndType() -> bool;
            inst fn get_IsGetOnlyCollection() -> bool;
            inst fn get_IsNullable() -> bool;
            inst fn get_IsRequired() -> bool;
            inst fn get_MemberInfo() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn get_MemberType() -> __il::Gc<crate::System::Type>;
            inst fn get_MemberTypeContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Order() -> i32;
            inst fn set_ConflictingMember(value: __il::Gc<crate::System::Runtime::Serialization::DataMember>);
            inst fn set_EmitDefaultValue(value: bool);
            inst fn set_HasConflictingNameAndType(value: bool);
            inst fn set_IsGetOnlyCollection(value: bool);
            inst fn set_IsNullable(value: bool);
            inst fn set_IsRequired(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Order(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+Serialization+DataMember+CriticalHelper")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "DataMember/CriticalHelper", feature = "System+Runtime+Serialization+DataMember+CriticalHelper")]
    class DataMember_CriticalHelper: __il::Il2CppObject {
        fields {
            pub memberTypeContract: __il::Gc<crate::System::Runtime::Serialization::DataContract>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub order: i32,
            pub isRequired: bool,
            pub emitDefaultValue: bool,
            pub isNullable: bool,
            pub isGetOnlyCollection: bool,
            pub memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>,
            pub hasConflictingNameAndType: bool,
            pub conflictingMember: __il::Gc<crate::System::Runtime::Serialization::DataMember>,
        }
        methods {
            ctor fn New(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>);
            inst fn _ctor(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) = ".ctor";
            inst fn get_ConflictingMember() -> __il::Gc<crate::System::Runtime::Serialization::DataMember>;
            inst fn get_EmitDefaultValue() -> bool;
            inst fn get_HasConflictingNameAndType() -> bool;
            inst fn get_IsGetOnlyCollection() -> bool;
            inst fn get_IsNullable() -> bool;
            inst fn get_IsRequired() -> bool;
            inst fn get_MemberInfo() -> __il::Gc<crate::System::Reflection::MemberInfo>;
            inst fn get_MemberType() -> __il::Gc<crate::System::Type>;
            inst fn get_MemberTypeContract() -> __il::Gc<crate::System::Runtime::Serialization::DataContract>;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Order() -> i32;
            inst fn set_ConflictingMember(value: __il::Gc<crate::System::Runtime::Serialization::DataMember>);
            inst fn set_EmitDefaultValue(value: bool);
            inst fn set_HasConflictingNameAndType(value: bool);
            inst fn set_IsGetOnlyCollection(value: bool);
            inst fn set_IsNullable(value: bool);
            inst fn set_IsRequired(value: bool);
            inst fn set_Name(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Order(value: i32);
        }
    }
}
