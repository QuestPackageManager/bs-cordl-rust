use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVRTask")]
cordl_type! {
    #[il2cpp("", "OVRTask", feature = "OVRTask")]
    class OVRTask: __il::Il2CppObject {
        consts {
            HashModifier1: u64 = 3573116690164977347u64;
            HashModifier2: u64 = 10871156337175269513u64;
        }
        types {
            #[cfg(feature = "OVRTask+Builder")]
            pub Builder = crate::GlobalNamespace::OVRTask_Builder;
            #[cfg(feature = "OVRTask+MultiTaskData_1")]
            pub MultiTaskData_1<T> = crate::GlobalNamespace::OVRTask_MultiTaskData_1<T>;
            #[cfg(feature = "OVRTask+MultiTaskData_2")]
            pub MultiTaskData_2<T1, T2> = crate::GlobalNamespace::OVRTask_MultiTaskData_2<T1, T2>;
            #[cfg(feature = "OVRTask+MultiTaskData_3")]
            pub MultiTaskData_3<T1, T2, T3> = crate::GlobalNamespace::OVRTask_MultiTaskData_3<T1, T2, T3>;
            #[cfg(feature = "OVRTask+MultiTaskData_4")]
            pub MultiTaskData_4<T1, T2, T3, T4> = crate::GlobalNamespace::OVRTask_MultiTaskData_4<T1, T2, T3, T4>;
            #[cfg(feature = "OVRTask+MultiTaskData_5")]
            pub MultiTaskData_5<T1, T2, T3, T4, T5> = crate::GlobalNamespace::OVRTask_MultiTaskData_5<T1, T2, T3, T4, T5>;
            #[cfg(feature = "OVRTask+MultiTaskData_6")]
            pub MultiTaskData_6<T1, T2, T3, T4, T5, T6> = crate::GlobalNamespace::OVRTask_MultiTaskData_6<T1, T2, T3, T4, T5, T6>;
            #[cfg(feature = "OVRTask+MultiTaskData_7")]
            pub MultiTaskData_7<T1, T2, T3, T4, T5, T6, T7> = crate::GlobalNamespace::OVRTask_MultiTaskData_7<T1, T2, T3, T4, T5, T6, T7>;
            #[cfg(feature = "OVRTask+MultiTaskData_8")]
            pub MultiTaskData_8<T1, T2, T3, T4, T5, T6, T7, T8> = crate::GlobalNamespace::OVRTask_MultiTaskData_8<T1, T2, T3, T4, T5, T6, T7, T8>;
        }
        methods {
            static fn Build_OVRPlugin_Result1(result: crate::GlobalNamespace::OVRPlugin_Result, requestId: u64) -> crate::GlobalNamespace::OVRTask_Builder = "Build";
            static fn Build_OVRPlugin_Result_OVRPlugin_EventType2(result: crate::GlobalNamespace::OVRPlugin_Result, requestId: u64, eventType: crate::GlobalNamespace::OVRPlugin_EventType) -> crate::GlobalNamespace::OVRTask_Builder = "Build";
            static fn Build__cordl_bool0(success: bool, requestId: u64) -> crate::GlobalNamespace::OVRTask_Builder = "Build";
            static fn Create<TResult>(taskId: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<TResult>;
            static fn FromGuid<TResult>(id: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<TResult>;
            static fn FromRequest_OVRPlugin_EventType1<TResult>(id: u64, eventType: crate::GlobalNamespace::OVRPlugin_EventType) -> crate::GlobalNamespace::OVRTask_1<TResult> = "FromRequest";
            static fn FromRequest_u64_0<TResult>(id: u64) -> crate::GlobalNamespace::OVRTask_1<TResult> = "FromRequest";
            static fn FromResult<TResult>(result: TResult) -> crate::GlobalNamespace::OVRTask_1<TResult>;
            static fn Get<TResult>(id: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<TResult>;
            static fn GetExisting_Guid0<TResult>(id: crate::System::Guid) -> crate::GlobalNamespace::OVRTask_1<TResult> = "GetExisting";
            static fn GetExisting_u64_1<TResult>(id: u64) -> crate::GlobalNamespace::OVRTask_1<TResult> = "GetExisting";
            static fn GetIdParts(id: crate::System::Guid) -> crate::System::ValueTuple_2<u64, u64>;
            static fn GetId_Guid3(value: crate::System::Guid) -> u64 = "GetId";
            static fn GetId_u64_2(value: u64) -> crate::System::Guid = "GetId";
            static fn GetId_u64_OVRPlugin_EventType1(handle: u64, eventType: crate::GlobalNamespace::OVRPlugin_EventType) -> crate::System::Guid = "GetId";
            static fn GetId_u64_u64_0(part1: u64, part2: u64) -> crate::System::Guid = "GetId";
            static fn RegisterType<TResult>();
            static fn SetResult_Guid0<TResult>(id: crate::System::Guid, result: TResult) = "SetResult";
            static fn SetResult_u64_1<TResult>(id: u64, result: TResult) = "SetResult";
            static fn TryGetPendingTask_Guid0<TResult>(id: crate::System::Guid, task: __il::ByRefMut<crate::GlobalNamespace::OVRTask_1<TResult>>) -> bool = "TryGetPendingTask";
            static fn TryGetPendingTask_u64_1<TResult>(id: u64, task: __il::ByRefMut<crate::GlobalNamespace::OVRTask_1<TResult>>) -> bool = "TryGetPendingTask";
            static fn WhenAll_IEnumerable_1_0<TResult>(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRTask_1<TResult>>>) -> crate::GlobalNamespace::OVRTask_1<__il::Gc<__il::Il2CppArray<TResult>>> = "WhenAll";
            static fn WhenAll_IEnumerable_1_List_1_1<TResult>(tasks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::OVRTask_1<TResult>>>, results: __il::Gc<crate::System::Collections::Generic::List_1<TResult>>) -> crate::GlobalNamespace::OVRTask_1<__il::Gc<crate::System::Collections::Generic::List_1<TResult>>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_2<T1, T2>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_2<T1, T2>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_OVRTask_1_3<T1, T2, T3>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_3<T1, T2, T3>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_4<T1, T2, T3, T4>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_4<T1, T2, T3, T4>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_5<T1, T2, T3, T4, T5>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_5<T1, T2, T3, T4, T5>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_6<T1, T2, T3, T4, T5, T6>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>, task6: crate::GlobalNamespace::OVRTask_1<T6>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_6<T1, T2, T3, T4, T5, T6>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_7<T1, T2, T3, T4, T5, T6, T7>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>, task6: crate::GlobalNamespace::OVRTask_1<T6>, task7: crate::GlobalNamespace::OVRTask_1<T7>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_7<T1, T2, T3, T4, T5, T6, T7>> = "WhenAll";
            static fn WhenAll_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_OVRTask_1_8<T1, T2, T3, T4, T5, T6, T7, T8>(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>, task6: crate::GlobalNamespace::OVRTask_1<T6>, task7: crate::GlobalNamespace::OVRTask_1<T7>, task8: crate::GlobalNamespace::OVRTask_1<T8>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_8<T1, T2, T3, T4, T5, T6, T7, crate::System::ValueTuple_1<T8>>> = "WhenAll";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+Builder")]
cordl_type! {
    #[il2cpp("", "OVRTask/Builder", feature = "OVRTask+Builder")]
    struct OVRTask_Builder {
        fields {
            pub _synchronousResult: crate::GlobalNamespace::OVRPlugin_Result,
            pub _taskId: crate::System::Guid,
        }
        methods {
            inst fn CastResult<TResult>() -> TResult;
            inst fn ToResultTask<TStatus>() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_1<TStatus>>;
            inst fn ToTask_0() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRPlugin_Result> = "ToTask";
            inst fn ToTask_1<TStatus>() -> crate::GlobalNamespace::OVRTask_1<TStatus> = "ToTask";
            inst fn ToTask_3<TValue, TStatus>() -> crate::GlobalNamespace::OVRTask_1<crate::GlobalNamespace::OVRResult_2<TValue, TStatus>> = "ToTask";
            inst fn ToTask_TResult2<TResult>(failureValue: TResult) -> crate::GlobalNamespace::OVRTask_1<TResult> = "ToTask";
            inst fn _ctor(synchronousResult: crate::GlobalNamespace::OVRPlugin_Result, taskId: crate::System::Guid) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_1")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`1", feature = "OVRTask+MultiTaskData_1")]
    class OVRTask_MultiTaskData_1<T>: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::OVRObjectPool_IPoolObject,
        }
        fields {
            pub CombinedTask: crate::GlobalNamespace::OVRTask_1<T>,
            pub Result: T,
            pub Remaining: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::System::Guid>>,
        }
        methods {
            inst fn AddTask(id: crate::System::Guid);
            ctor fn New();
            inst fn OVRObjectPool_IPoolObject_OnGet() = "OVRObjectPool.IPoolObject.OnGet";
            inst fn OVRObjectPool_IPoolObject_OnReturn() = "OVRObjectPool.IPoolObject.OnReturn";
            inst fn OnResult(taskId: crate::System::Guid);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_2")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`2", feature = "OVRTask+MultiTaskData_2")]
    class OVRTask_MultiTaskData_2<T1, T2>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_2<T1, T2>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_2<T1, T2>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_3")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`3", feature = "OVRTask+MultiTaskData_3")]
    class OVRTask_MultiTaskData_3<T1, T2, T3>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_3<T1, T2, T3>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_3<T1, T2, T3>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_4")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`4", feature = "OVRTask+MultiTaskData_4")]
    class OVRTask_MultiTaskData_4<T1, T2, T3, T4>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_4<T1, T2, T3, T4>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_4<T1, T2, T3, T4>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_5")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`5", feature = "OVRTask+MultiTaskData_5")]
    class OVRTask_MultiTaskData_5<T1, T2, T3, T4, T5>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_5<T1, T2, T3, T4, T5>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_5<T1, T2, T3, T4, T5>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_6")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`6", feature = "OVRTask+MultiTaskData_6")]
    class OVRTask_MultiTaskData_6<T1, T2, T3, T4, T5, T6>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_6<T1, T2, T3, T4, T5, T6>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>, task6: crate::GlobalNamespace::OVRTask_1<T6>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_6<T1, T2, T3, T4, T5, T6>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_7")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`7", feature = "OVRTask+MultiTaskData_7")]
    class OVRTask_MultiTaskData_7<T1, T2, T3, T4, T5, T6, T7>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_7<T1, T2, T3, T4, T5, T6, T7>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>, task6: crate::GlobalNamespace::OVRTask_1<T6>, task7: crate::GlobalNamespace::OVRTask_1<T7>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_7<T1, T2, T3, T4, T5, T6, T7>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVRTask+MultiTaskData_8")]
cordl_type! {
    #[il2cpp("", "OVRTask/MultiTaskData`8", feature = "OVRTask+MultiTaskData_8")]
    class OVRTask_MultiTaskData_8<T1, T2, T3, T4, T5, T6, T7, T8>: crate::GlobalNamespace::OVRTask_MultiTaskData_1<crate::System::ValueTuple_8<T1, T2, T3, T4, T5, T6, T7, crate::System::ValueTuple_1<T8>>> {
        methods {
            static fn Get(task1: crate::GlobalNamespace::OVRTask_1<T1>, task2: crate::GlobalNamespace::OVRTask_1<T2>, task3: crate::GlobalNamespace::OVRTask_1<T3>, task4: crate::GlobalNamespace::OVRTask_1<T4>, task5: crate::GlobalNamespace::OVRTask_1<T5>, task6: crate::GlobalNamespace::OVRTask_1<T6>, task7: crate::GlobalNamespace::OVRTask_1<T7>, task8: crate::GlobalNamespace::OVRTask_1<T8>) -> crate::GlobalNamespace::OVRTask_1<crate::System::ValueTuple_8<T1, T2, T3, T4, T5, T6, T7, crate::System::ValueTuple_1<T8>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
