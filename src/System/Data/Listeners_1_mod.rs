use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+Listeners_1")]
cordl_type! {
    #[il2cpp("System.Data", "Listeners`1", feature = "System+Data+Listeners_1")]
    class Listeners_1<TElem>: __il::Il2CppObject {
        fields {
            pub _listeners: __il::Gc<crate::System::Collections::Generic::List_1<TElem>>,
            pub _filter: __il::Gc<crate::System::Data::Listeners_1_Func_2<TElem, TElem, bool>>,
            pub _objectID: i32,
            pub _listenerReaderCount: i32,
        }
        types {
            #[cfg(feature = "System+Data+Listeners_1+Action_4")]
            pub Action_4<T1, T2, T3, T4> = crate::System::Data::Listeners_1_Action_4<TElem, T1, T2, T3, T4>;
            #[cfg(feature = "System+Data+Listeners_1+Func_2")]
            pub Func_2<T1, TResult> = crate::System::Data::Listeners_1_Func_2<TElem, T1, TResult>;
        }
        methods {
            inst fn Add(listener: TElem);
            inst fn IndexOfReference(listener: TElem) -> i32;
            ctor fn New(ObjectID: i32, notifyFilter: __il::Gc<crate::System::Data::Listeners_1_Func_2<TElem, TElem, bool>>);
            inst fn Notify<T1, T2, T3>(arg1: T1, arg2: T2, arg3: T3, action: __il::Gc<crate::System::Data::Listeners_1_Action_4<TElem, TElem, T1, T2, T3>>);
            inst fn Remove(listener: TElem);
            inst fn RemoveNullListeners(nullIndex: i32);
            inst fn _ctor(ObjectID: i32, notifyFilter: __il::Gc<crate::System::Data::Listeners_1_Func_2<TElem, TElem, bool>>) = ".ctor";
            inst fn get_HasListeners() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+Listeners_1+Action_4")]
cordl_type! {
    #[il2cpp("System.Data", "Listeners`1/Action`4", feature = "System+Data+Listeners_1+Action_4")]
    class Listeners_1_Action_4<TElem, T1, T2, T3, T4>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg1: T1, arg2: T2, arg3: T3, arg4: T4);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Data+Listeners_1+Func_2")]
cordl_type! {
    #[il2cpp("System.Data", "Listeners`1/Func`2", feature = "System+Data+Listeners_1+Func_2")]
    class Listeners_1_Func_2<TElem, T1, TResult>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(arg1: T1) -> TResult;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
