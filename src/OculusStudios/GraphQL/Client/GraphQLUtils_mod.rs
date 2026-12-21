use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLUtils")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLUtils", feature = "OculusStudios+GraphQL+Client+GraphQLUtils")]
    class GraphQLUtils: __il::Il2CppObject {
        consts {
            UNKNOWN_ENUM_VALUE: &'static str = "__UnknownValue";
        }
        methods {
            static fn Convert4Json(inDict: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            static fn ConvertObject2Json(item: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn ConvertString2Enum_Il2CppString0<T>(str: __il::Gc<__il::Il2CppString>) -> T = "ConvertString2Enum";
            static fn ConvertString2Enum_List_1_1<T>(strList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Collections::Generic::List_1<T>> = "ConvertString2Enum";
            static fn DeserializeAsync<T>(data: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<T>>;
            static fn IsUnknown<T>(enumValue: T) -> bool;
        }
    }
}
