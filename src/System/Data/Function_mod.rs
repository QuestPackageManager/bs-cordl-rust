use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Function")]
cordl_type! {
    #[il2cpp("System.Data", "Function", feature = "System+Data+Function")]
    class Function: __il::Il2CppObject {
        fields {
            pub _name: __il::Gc<__il::Il2CppString>,
            pub _id: crate::System::Data::FunctionId,
            pub _result: __il::Gc<crate::System::Type>,
            pub _isValidateArguments: bool,
            pub _isVariantArgumentList: bool,
            pub _argumentCount: i32,
            pub _parameters: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, id: crate::System::Data::FunctionId, result: __il::Gc<crate::System::Type>, IsValidateArguments: bool, IsVariantArgumentList: bool, argumentCount: i32, a1: __il::Gc<crate::System::Type>, a2: __il::Gc<crate::System::Type>, a3: __il::Gc<crate::System::Type>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, id: crate::System::Data::FunctionId, result: __il::Gc<crate::System::Type>, IsValidateArguments: bool, IsVariantArgumentList: bool, argumentCount: i32, a1: __il::Gc<crate::System::Type>, a2: __il::Gc<crate::System::Type>, a3: __il::Gc<crate::System::Type>) = ".ctor";
        }
    }
}
