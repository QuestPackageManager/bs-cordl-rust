use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SerializationInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SerializationInfo", feature = "System+Runtime+Serialization+SerializationInfo")]
    class SerializationInfo: __il::Il2CppObject {
        fields {
            pub m_members: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub m_data: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub m_types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
            pub m_nameToIndex: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, i32>>,
            pub m_currMember: i32,
            pub m_converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>,
            pub m_fullTypeName: __il::Gc<__il::Il2CppString>,
            pub m_assemName: __il::Gc<__il::Il2CppString>,
            pub objectType: __il::Gc<crate::System::Type>,
            pub isFullTypeNameSetExplicit: bool,
            pub isAssemblyNameSetExplicit: bool,
            pub requireSameTokenInPartialTrust: bool,
        }
        methods {
            inst fn AddValueInternal(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn AddValue_DateTime9(name: __il::Gc<__il::Il2CppString>, value: crate::System::DateTime) = "AddValue";
            inst fn AddValue_Il2CppObject1(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>) = "AddValue";
            inst fn AddValue_Il2CppObject_Type0(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>) = "AddValue";
            inst fn AddValue__cordl_bool2(name: __il::Gc<__il::Il2CppString>, value: bool) = "AddValue";
            inst fn AddValue_f32_8(name: __il::Gc<__il::Il2CppString>, value: f32) = "AddValue";
            inst fn AddValue_i16_4(name: __il::Gc<__il::Il2CppString>, value: i16) = "AddValue";
            inst fn AddValue_i32_5(name: __il::Gc<__il::Il2CppString>, value: i32) = "AddValue";
            inst fn AddValue_i64_6(name: __il::Gc<__il::Il2CppString>, value: i64) = "AddValue";
            inst fn AddValue_u64_7(name: __il::Gc<__il::Il2CppString>, value: u64) = "AddValue";
            inst fn AddValue_u8_3(name: __il::Gc<__il::Il2CppString>, value: u8) = "AddValue";
            static fn Compare(a: __il::Gc<__il::Il2CppArray<u8>>, b: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn DemandForUnsafeAssemblyNameAssignments(originalAssemblyName: __il::Gc<__il::Il2CppString>, newAssemblyName: __il::Gc<__il::Il2CppString>);
            inst fn ExpandArrays();
            inst fn FindElement(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetBoolean(name: __il::Gc<__il::Il2CppString>) -> bool;
            inst fn GetElement(name: __il::Gc<__il::Il2CppString>, foundType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetElementNoThrow(name: __il::Gc<__il::Il2CppString>, foundType: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Runtime::Serialization::SerializationInfoEnumerator>;
            inst fn GetInt32(name: __il::Gc<__il::Il2CppString>) -> i32;
            inst fn GetInt64(name: __il::Gc<__il::Il2CppString>) -> i64;
            inst fn GetSingle(name: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn GetString(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetValue(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            inst fn GetValueNoThrow(name: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn IsAssemblyNameAssignmentSafe(originalAssemblyName: __il::Gc<__il::Il2CppString>, newAssemblyName: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_Type_IFormatterConverter0(_cordl_type: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>);
            ctor fn New__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, requireSameTokenInPartialTrust: bool);
            inst fn SetType(_cordl_type: __il::Gc<crate::System::Type>);
            inst fn UpdateValue(name: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppObject>, _cordl_type: __il::Gc<crate::System::Type>);
            inst fn _ctor_Type_IFormatterConverter0(_cordl_type: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>) = ".ctor";
            inst fn _ctor__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, converter: __il::Gc<crate::System::Runtime::Serialization::IFormatterConverter>, requireSameTokenInPartialTrust: bool) = ".ctor";
            inst fn get_AssemblyName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FullTypeName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_IsAssemblyNameSetExplicit() -> bool;
            inst fn get_IsFullTypeNameSetExplicit() -> bool;
            inst fn get_MemberCount() -> i32;
            inst fn get_ObjectType() -> __il::Gc<crate::System::Type>;
        }
    }
}
