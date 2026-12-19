using System;
using System.Runtime.InteropServices;

namespace Interop
{
    [StructLayout(LayoutKind.Sequential)]
    internal struct RawString
    {
        public unsafe char* data;
        public uint len;
        public unsafe void* handle;
        
        public unsafe string GetValue()
        {
            return Marshal.PtrToStringUTF8((IntPtr)data, (int)len);;
        }
        
        public unsafe void Free()
        {
            NativeFunctions.ufb_raw_string_free(handle);
        }
    }
}