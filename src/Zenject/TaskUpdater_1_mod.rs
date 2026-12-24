use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+TaskUpdater_1")]
cordl_type! {
    #[il2cpp("Zenject", "TaskUpdater`1", feature = "Zenject+TaskUpdater_1")]
    class TaskUpdater_1<TTask>: __il::Il2CppObject, contract = TaskUpdater_1_Methods {
        fields {
            pub _tasks: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::Zenject::TaskUpdater_1_TaskInfo<TTask>>>>,
            pub _queuedTasks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::TaskUpdater_1_TaskInfo<TTask>>>>,
        }
        types {
            #[cfg(feature = "Zenject+TaskUpdater_1+TaskInfo")]
            pub TaskInfo = crate::Zenject::TaskUpdater_1_TaskInfo<TTask>;
        }
        methods {
            inst fn AddQueuedTasks();
            inst fn AddTask(task: TTask, priority: i32);
            inst fn AddTaskInternal(task: TTask, priority: i32);
            inst fn ClearRemovedTasks(tasks: __il::Gc<crate::System::Collections::Generic::LinkedList_1<__il::Gc<crate::Zenject::TaskUpdater_1_TaskInfo<TTask>>>>);
            inst fn InsertTaskSorted(task: __il::Gc<crate::Zenject::TaskUpdater_1_TaskInfo<TTask>>);
            ctor fn New();
            inst fn OnFrameStart();
            inst fn RemoveTask(task: TTask);
            inst fn UpdateAll();
            abstract(4) fn UpdateItem(task: TTask);
            inst fn UpdateRange(minPriority: i32, maxPriority: i32);
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
            inst fn get_ActiveTasks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::TaskUpdater_1_TaskInfo<TTask>>>>;
            inst fn get_AllTasks() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::Zenject::TaskUpdater_1_TaskInfo<TTask>>>>;
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+TaskUpdater_1+TaskInfo")]
cordl_type! {
    #[il2cpp("Zenject", "TaskUpdater`1/TaskInfo", feature = "Zenject+TaskUpdater_1+TaskInfo")]
    class TaskUpdater_1_TaskInfo<TTask>: __il::Il2CppObject {
        fields {
            pub Task: TTask,
            pub Priority: i32,
            pub IsRemoved: bool,
        }
        methods {
            ctor fn New(task: TTask, priority: i32);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(task: TTask, priority: i32) = ".ctor";
        }
    }
}
