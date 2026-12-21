use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+CustomAttributeExtensions")]
cordl_type! {
    #[il2cpp("System.Reflection", "CustomAttributeExtensions", feature = "System+Reflection+CustomAttributeExtensions")]
    class CustomAttributeExtensions: __il::Il2CppObject {
        methods {
            static fn GetCustomAttribute_Assembly2<T>(element: __il::Gc<crate::System::Reflection::Assembly>) -> T = "GetCustomAttribute";
            static fn GetCustomAttribute_Assembly_Type0(element: __il::Gc<crate::System::Reflection::Assembly>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttribute_MemberInfo3<T>(element: __il::Gc<crate::System::Reflection::MemberInfo>) -> T = "GetCustomAttribute";
            static fn GetCustomAttribute_MemberInfo_Type1(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttribute_MemberInfo_Type__cordl_bool4(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Attribute> = "GetCustomAttribute";
            static fn GetCustomAttribute_MemberInfo__cordl_bool5<T>(element: __il::Gc<crate::System::Reflection::MemberInfo>, inherit: bool) -> T = "GetCustomAttribute";
            static fn GetCustomAttributes_Assembly0(element: __il::Gc<crate::System::Reflection::Assembly>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo1(element: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo3<T>(element: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo_Type2(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo_Type__cordl_bool4(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>, inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>> = "GetCustomAttributes";
            static fn GetCustomAttributes_MemberInfo__cordl_bool5<T>(element: __il::Gc<crate::System::Reflection::MemberInfo>, inherit: bool) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>> = "GetCustomAttributes";
            static fn IsDefined(element: __il::Gc<crate::System::Reflection::MemberInfo>, attributeType: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}
