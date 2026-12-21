use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+CustomAttributeData")]
cordl_type! {
    #[il2cpp("System.Reflection", "CustomAttributeData", feature = "System+Reflection+CustomAttributeData")]
    class CustomAttributeData: __il::Il2CppObject {
        fields {
            pub ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>,
            pub ctorArgs: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeTypedArgument>>,
            pub namedArgs: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeNamedArgument>>,
            pub lazyData: __il::Gc<crate::System::Reflection::CustomAttributeData_LazyCAttrData>,
        }
        types {
            #[cfg(feature = "System+Reflection+CustomAttributeData+LazyCAttrData")]
            pub LazyCAttrData = crate::System::Reflection::CustomAttributeData_LazyCAttrData;
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetCustomAttributesInternal(target: __il::Gc<crate::System::RuntimeType>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>>;
            static fn GetCustomAttributes_Assembly0(target: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo1(target: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_Module2(target: __il::Gc<crate::System::Reflection::Module>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_ParameterInfo3(target: __il::Gc<crate::System::Reflection::ParameterInfo>) -> __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Reflection::CustomAttributeData>>> = "GetCustomAttributes";
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_ConstructorInfo2(ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>);
            ctor fn New_ConstructorInfo_Assembly_IntPtr_u32_1(ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, assembly: __il::Gc<crate::System::Reflection::Assembly>, data: crate::System::IntPtr, data_length: u32);
            ctor fn New_ConstructorInfo_IList_1_IList_1_3(ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, ctorArgs: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeTypedArgument>>, namedArgs: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeNamedArgument>>);
            inst fn ResolveArguments();
            static fn ResolveArgumentsInternal(ctor: __il::Gc<crate::System::Reflection::ConstructorInfo>, assembly: __il::Gc<crate::System::Reflection::Assembly>, data: crate::System::IntPtr, data_length: u32, ctorArgs: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>, namedArgs: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn UnboxValues<T>(values: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_ConstructorInfo2(ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>) = ".ctor";
            inst fn _ctor_ConstructorInfo_Assembly_IntPtr_u32_1(ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, assembly: __il::Gc<crate::System::Reflection::Assembly>, data: crate::System::IntPtr, data_length: u32) = ".ctor";
            inst fn _ctor_ConstructorInfo_IList_1_IList_1_3(ctorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, ctorArgs: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeTypedArgument>>, namedArgs: __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeNamedArgument>>) = ".ctor";
            inst fn get_AttributeType() -> __il::Gc<crate::System::Type>;
            virtual(4) fn get_Constructor() -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
            virtual(5) fn get_ConstructorArguments() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeTypedArgument>>;
            virtual(6) fn get_NamedArguments() -> __il::Gc<crate::System::Collections::Generic::IList_1<crate::System::Reflection::CustomAttributeNamedArgument>>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Reflection+CustomAttributeData+LazyCAttrData")]
cordl_type! {
    #[il2cpp("System.Reflection", "CustomAttributeData/LazyCAttrData", feature = "System+Reflection+CustomAttributeData+LazyCAttrData")]
    class CustomAttributeData_LazyCAttrData: __il::Il2CppObject {
        fields {
            pub assembly: __il::Gc<crate::System::Reflection::Assembly>,
            pub data: crate::System::IntPtr,
            pub data_length: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
