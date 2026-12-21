use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Lazy_1")]
cordl_type! {
    #[il2cpp("System", "Lazy`1", feature = "System+Lazy_1")]
    class Lazy_1<T>: __il::Il2CppObject {
        fields {
            pub _state: __il::Gc<crate::System::LazyHelper>,
            pub _factory: __il::Gc<crate::System::Func_1<T>>,
            pub _value: T,
        }
        methods {
            inst fn CreateValue() -> T;
            static fn CreateViaDefaultConstructor() -> T;
            inst fn ExecutionAndPublication(executionAndPublication: __il::Gc<crate::System::LazyHelper>, useDefaultConstructor: bool);
            ctor fn New_0();
            ctor fn New_Func_1_1(valueFactory: __il::Gc<crate::System::Func_1<T>>);
            ctor fn New_Func_1_LazyThreadSafetyMode__cordl_bool4(valueFactory: __il::Gc<crate::System::Func_1<T>>, mode: crate::System::Threading::LazyThreadSafetyMode, useDefaultConstructor: bool);
            ctor fn New_Func_1__cordl_bool3(valueFactory: __il::Gc<crate::System::Func_1<T>>, isThreadSafe: bool);
            ctor fn New__cordl_bool2(isThreadSafe: bool);
            inst fn PublicationOnly(publicationOnly: __il::Gc<crate::System::LazyHelper>, possibleValue: T);
            inst fn PublicationOnlyViaConstructor(initializer: __il::Gc<crate::System::LazyHelper>);
            inst fn PublicationOnlyViaFactory(initializer: __il::Gc<crate::System::LazyHelper>);
            inst fn PublicationOnlyWaitForOtherThreadToPublish();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn ViaConstructor();
            inst fn ViaFactory(mode: crate::System::Threading::LazyThreadSafetyMode);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Func_1_1(valueFactory: __il::Gc<crate::System::Func_1<T>>) = ".ctor";
            inst fn _ctor_Func_1_LazyThreadSafetyMode__cordl_bool4(valueFactory: __il::Gc<crate::System::Func_1<T>>, mode: crate::System::Threading::LazyThreadSafetyMode, useDefaultConstructor: bool) = ".ctor";
            inst fn _ctor_Func_1__cordl_bool3(valueFactory: __il::Gc<crate::System::Func_1<T>>, isThreadSafe: bool) = ".ctor";
            inst fn _ctor__cordl_bool2(isThreadSafe: bool) = ".ctor";
            inst fn get_IsValueCreated() -> bool;
            inst fn get_Value() -> T;
        }
    }
}
