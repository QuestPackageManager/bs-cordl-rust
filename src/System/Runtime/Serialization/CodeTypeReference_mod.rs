use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CodeTypeReference")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CodeTypeReference", feature = "System+Runtime+Serialization+CodeTypeReference")]
    class CodeTypeReference: __il::Il2CppObject {
        fields {
            pub baseType: __il::Gc<__il::Il2CppString>,
            pub arrayRank: i32,
            pub arrayElementType: __il::Gc<crate::System::Runtime::Serialization::CodeTypeReference>,
            pub typeArguments: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::CodeTypeReference>>>,
            pub referenceOptions: crate::System::Runtime::Serialization::CodeTypeReferenceOptions,
            pub needsFixup: bool,
        }
        methods {
            inst fn Initialize_CodeTypeReferenceOptions1(typeName: __il::Gc<__il::Il2CppString>, options: crate::System::Runtime::Serialization::CodeTypeReferenceOptions) = "Initialize";
            inst fn Initialize_Il2CppString0(typeName: __il::Gc<__il::Il2CppString>) = "Initialize";
            ctor fn New_CodeTypeReference_i32_2(arrayType: __il::Gc<crate::System::Runtime::Serialization::CodeTypeReference>, rank: i32);
            ctor fn New_Il2CppString1(typeName: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_CodeTypeReferenceOptions0(typeName: __il::Gc<__il::Il2CppString>, codeTypeReferenceOption: crate::System::Runtime::Serialization::CodeTypeReferenceOptions);
            inst fn RipOffAssemblyInformationFromTypeName(typeName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_CodeTypeReference_i32_2(arrayType: __il::Gc<crate::System::Runtime::Serialization::CodeTypeReference>, rank: i32) = ".ctor";
            inst fn _ctor_Il2CppString1(typeName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_CodeTypeReferenceOptions0(typeName: __il::Gc<__il::Il2CppString>, codeTypeReferenceOption: crate::System::Runtime::Serialization::CodeTypeReferenceOptions) = ".ctor";
            inst fn get_BaseType() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Options() -> crate::System::Runtime::Serialization::CodeTypeReferenceOptions;
            inst fn get_TypeArguments() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Runtime::Serialization::CodeTypeReference>>>;
            inst fn set_Options(value: crate::System::Runtime::Serialization::CodeTypeReferenceOptions);
        }
    }
}
