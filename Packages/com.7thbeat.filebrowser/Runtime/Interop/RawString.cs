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
    
    [StructLayout(LayoutKind.Sequential)]
    internal struct RawStringArray
    {
        public unsafe RawString* data;
        public uint len;
        public unsafe void* handle;
        
        public unsafe string[] GetValue()
        {
            var result = new string[len];
            for (int i = 0; i < len; i++)
            {
                result[i] = data[i].GetValue();
            }
            
            return result;
        }
        
        public unsafe void FreeAllContents()
        {
            for (int i = 0; i < len; i++)
            {
                data[i].Free();
            }    
        }

        public unsafe void Free()
        {
            NativeFunctions.ufb_raw_string_array_free(handle);
        }
    }
}