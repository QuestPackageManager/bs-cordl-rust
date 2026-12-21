use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+Process")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Process", feature = "System+Diagnostics+Process")]
    class Process: crate::System::ComponentModel::Component {
        fields {
            pub haveProcessId: bool,
            pub processId: i32,
            pub haveProcessHandle: bool,
            pub m_processHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>,
            pub isRemoteMachine: bool,
            pub machineName: __il::Gc<__il::Il2CppString>,
            pub m_processAccess: i32,
            pub threads: __il::Gc<crate::System::Diagnostics::ProcessThreadCollection>,
            pub modules: __il::Gc<crate::System::Diagnostics::ProcessModuleCollection>,
            pub haveWorkingSetLimits: bool,
            pub havePriorityClass: bool,
            pub startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>,
            pub watchForExit: bool,
            pub watchingForExit: bool,
            pub onExited: __il::Gc<crate::System::EventHandler>,
            pub exited: bool,
            pub exitCode: i32,
            pub signaled: bool,
            pub haveExitTime: bool,
            pub raisedOnExited: bool,
            pub registeredWaitHandle: __il::Gc<crate::System::Threading::RegisteredWaitHandle>,
            pub waitHandle: __il::Gc<crate::System::Threading::WaitHandle>,
            pub synchronizingObject: __il::Gc<crate::System::ComponentModel::ISynchronizeInvoke>,
            pub standardOutput: __il::Gc<crate::System::IO::StreamReader>,
            pub standardInput: __il::Gc<crate::System::IO::StreamWriter>,
            pub standardError: __il::Gc<crate::System::IO::StreamReader>,
            pub disposed: bool,
            pub outputStreamReadMode: crate::System::Diagnostics::Process_StreamReadMode,
            pub errorStreamReadMode: crate::System::Diagnostics::Process_StreamReadMode,
            pub inputStreamReadMode: crate::System::Diagnostics::Process_StreamReadMode,
            pub output: __il::Gc<crate::System::Diagnostics::AsyncStreamReader>,
            pub error: __il::Gc<crate::System::Diagnostics::AsyncStreamReader>,
            pub process_name: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "System+Diagnostics+Process+ProcInfo")]
            pub ProcInfo = crate::System::Diagnostics::Process_ProcInfo;
            #[cfg(feature = "System+Diagnostics+Process+State")]
            pub State = crate::System::Diagnostics::Process_State;
            #[cfg(feature = "System+Diagnostics+Process+StreamReadMode")]
            pub StreamReadMode = crate::System::Diagnostics::Process_StreamReadMode;
        }
        methods {
            inst fn Close();
            inst fn CompletionCallback(context: __il::Gc<__il::Il2CppObject>, wasSignaled: bool);
            static fn CreatePipe(read: __il::ByRefMut<crate::System::IntPtr>, write: __il::ByRefMut<crate::System::IntPtr>, writeDirection: bool);
            static fn CreateProcess_internal(startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>, stdin: crate::System::IntPtr, stdout: crate::System::IntPtr, stderr: crate::System::IntPtr, procInfo: __il::ByRefMut<crate::System::Diagnostics::Process_ProcInfo>) -> bool;
            virtual(10) fn Dispose(disposing: bool);
            inst fn EnsureState(state: crate::System::Diagnostics::Process_State);
            inst fn EnsureWatchingForExit();
            static fn FillUserInfo(startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>, procInfo: __il::ByRefMut<crate::System::Diagnostics::Process_ProcInfo>);
            static fn GetCurrentProcess() -> __il::Gc<crate::System::Diagnostics::Process>;
            static fn GetProcessById_Il2CppString1(processId: i32, machineName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Diagnostics::Process> = "GetProcessById";
            static fn GetProcessById_i32_0(processId: i32) -> __il::Gc<crate::System::Diagnostics::Process> = "GetProcessById";
            inst fn GetProcessHandle__cordl_bool0(access: i32, throwIfExited: bool) -> __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle> = "GetProcessHandle";
            inst fn GetProcessHandle_i32_1(access: i32) -> __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle> = "GetProcessHandle";
            inst fn GetProcessTimes() -> __il::Gc<crate::System::Diagnostics::ProcessThreadTimes>;
            static fn GetProcess_internal(pid: i32) -> crate::System::IntPtr;
            static fn IsLocalMachine(machineName: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_0();
            ctor fn New_Il2CppString__cordl_bool_i32_ProcessInfo1(machineName: __il::Gc<__il::Il2CppString>, isRemoteMachine: bool, processId: i32, processInfo: __il::Gc<crate::System::Diagnostics::ProcessInfo>);
            ctor fn New_SafeProcessHandle_i32_2(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>, id: i32);
            inst fn OnExited();
            inst fn OpenProcessHandle(access: i32) -> __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>;
            static fn ProcessName_icall(handle: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn ProcessName_internal(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>) -> __il::Gc<__il::Il2CppString>;
            inst fn RaiseOnExited();
            inst fn Refresh();
            inst fn ReleaseProcessHandle(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>);
            inst fn SetProcessHandle(processHandle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>);
            inst fn SetProcessId(processId: i32);
            static fn ShellExecuteEx_internal(startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>, procInfo: __il::ByRefMut<crate::System::Diagnostics::Process_ProcInfo>) -> bool;
            inst fn StartWithCreateProcess(startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>) -> bool;
            inst fn StartWithShellExecuteEx(startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>) -> bool;
            inst fn Start_0() -> bool = "Start";
            static fn Start_ProcessStartInfo1(startInfo: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>) -> __il::Gc<crate::System::Diagnostics::Process> = "Start";
            inst fn StopWatchingForExit();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn WaitForExit_1() = "WaitForExit";
            inst fn WaitForExit_i32_0(milliseconds: i32) -> bool = "WaitForExit";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool_i32_ProcessInfo1(machineName: __il::Gc<__il::Il2CppString>, isRemoteMachine: bool, processId: i32, processInfo: __il::Gc<crate::System::Diagnostics::ProcessInfo>) = ".ctor";
            inst fn _ctor_SafeProcessHandle_i32_2(handle: __il::Gc<crate::Microsoft::Win32::SafeHandles::SafeProcessHandle>, id: i32) = ".ctor";
            inst fn get_Associated() -> bool;
            inst fn get_ExitCode() -> i32;
            inst fn get_Handle() -> crate::System::IntPtr;
            inst fn get_HasExited() -> bool;
            inst fn get_Id() -> i32;
            static fn get_IsWindows() -> bool;
            inst fn get_ProcessName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_StandardError() -> __il::Gc<crate::System::IO::StreamReader>;
            inst fn get_StandardOutput() -> __il::Gc<crate::System::IO::StreamReader>;
            inst fn get_StartInfo() -> __il::Gc<crate::System::Diagnostics::ProcessStartInfo>;
            inst fn get_SynchronizingObject() -> __il::Gc<crate::System::ComponentModel::ISynchronizeInvoke>;
            inst fn get_TotalProcessorTime() -> crate::System::TimeSpan;
            inst fn set_StartInfo(value: __il::Gc<crate::System::Diagnostics::ProcessStartInfo>);
        }
    }
}
#[cfg(feature = "cordl_class_System+Diagnostics+Process+ProcInfo")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Process/ProcInfo", feature = "System+Diagnostics+Process+ProcInfo")]
    struct Process_ProcInfo {
        fields {
            pub process_handle: crate::System::IntPtr,
            pub pid: i32,
            pub envVariables: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub UserName: __il::Gc<__il::Il2CppString>,
            pub Domain: __il::Gc<__il::Il2CppString>,
            pub Password: crate::System::IntPtr,
            pub LoadUserProfile: bool,
        }
    }
}
#[cfg(feature = "cordl_class_System+Diagnostics+Process+State")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Process/State")]
    enum Process_State: i32 {
        Associated = 32i32,
        Exited = 16i32,
        HaveId = 1i32,
        HaveNtProcessInfo = 12i32,
        HaveProcessInfo = 8i32,
        IsLocal = 2i32,
        IsNt = 4i32,
        IsWin2k = 64i32,
    }
}
#[cfg(feature = "cordl_class_System+Diagnostics+Process+StreamReadMode")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "Process/StreamReadMode")]
    enum Process_StreamReadMode: i32 {
        asyncMode = 2i32,
        syncMode = 1i32,
        undefined = 0i32,
    }
}
