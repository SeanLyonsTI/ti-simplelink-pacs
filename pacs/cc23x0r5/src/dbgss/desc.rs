#[doc = "Register `DESC` reader"]
pub type R = crate::R<DescSpec>;
#[doc = "Minor revision of IP (0-15).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Minrev {
    #[doc = "15: Maximum possible value"]
    Max = 15,
    #[doc = "0: Minimum Value"]
    Min = 0,
}
impl From<Minrev> for u8 {
    #[inline(always)]
    fn from(variant: Minrev) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Minrev {
    type Ux = u8;
}
impl crate::IsEnum for Minrev {}
#[doc = "Field `MINREV` reader - Minor revision of IP (0-15)."]
pub type MinrevR = crate::FieldReader<Minrev>;
impl MinrevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Minrev> {
        match self.bits {
            15 => Some(Minrev::Max),
            0 => Some(Minrev::Min),
            _ => None,
        }
    }
    #[doc = "Maximum possible value"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Minrev::Max
    }
    #[doc = "Minimum Value"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Minrev::Min
    }
}
#[doc = "Major revision of IP (0-15).\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Majrev {
    #[doc = "15: Maximum possible value"]
    Max = 15,
    #[doc = "0: Minimum Value"]
    Min = 0,
}
impl From<Majrev> for u8 {
    #[inline(always)]
    fn from(variant: Majrev) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Majrev {
    type Ux = u8;
}
impl crate::IsEnum for Majrev {}
#[doc = "Field `MAJREV` reader - Major revision of IP (0-15)."]
pub type MajrevR = crate::FieldReader<Majrev>;
impl MajrevR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Majrev> {
        match self.bits {
            15 => Some(Majrev::Max),
            0 => Some(Majrev::Min),
            _ => None,
        }
    }
    #[doc = "Maximum possible value"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Majrev::Max
    }
    #[doc = "Minimum Value"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Majrev::Min
    }
}
#[doc = "IP Instance ID number. If multiple instances of IP exist in the device, this field can identify the instance number (0-15).\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Instidx {
    #[doc = "15: Maximum possible value"]
    Max = 15,
    #[doc = "0: Minimum Value"]
    Min = 0,
}
impl From<Instidx> for u8 {
    #[inline(always)]
    fn from(variant: Instidx) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Instidx {
    type Ux = u8;
}
impl crate::IsEnum for Instidx {}
#[doc = "Field `INSTIDX` reader - IP Instance ID number. If multiple instances of IP exist in the device, this field can identify the instance number (0-15)."]
pub type InstidxR = crate::FieldReader<Instidx>;
impl InstidxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Instidx> {
        match self.bits {
            15 => Some(Instidx::Max),
            0 => Some(Instidx::Min),
            _ => None,
        }
    }
    #[doc = "Maximum possible value"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Instidx::Max
    }
    #[doc = "Minimum Value"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Instidx::Min
    }
}
#[doc = "Standard IP MMR block offset. Standard IP MMRs are the set of from aggregated IRQ registers till DTB. 0: Standard IP MMRs do not exist 0x1-0xF: Standard IP MMRs begin at offset of (64*STDIPOFF from the base IP address) 0: STDIP MMRs do not exist 0x1-0xF: These MMRs begin at offset 64*STDIPOFF from IP base address\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Stdipoff {
    #[doc = "15: Maximum possible value"]
    Max = 15,
    #[doc = "0: Minimum Value"]
    Min = 0,
}
impl From<Stdipoff> for u8 {
    #[inline(always)]
    fn from(variant: Stdipoff) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Stdipoff {
    type Ux = u8;
}
impl crate::IsEnum for Stdipoff {}
#[doc = "Field `STDIPOFF` reader - Standard IP MMR block offset. Standard IP MMRs are the set of from aggregated IRQ registers till DTB. 0: Standard IP MMRs do not exist 0x1-0xF: Standard IP MMRs begin at offset of (64*STDIPOFF from the base IP address) 0: STDIP MMRs do not exist 0x1-0xF: These MMRs begin at offset 64*STDIPOFF from IP base address"]
pub type StdipoffR = crate::FieldReader<Stdipoff>;
impl StdipoffR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Stdipoff> {
        match self.bits {
            15 => Some(Stdipoff::Max),
            0 => Some(Stdipoff::Min),
            _ => None,
        }
    }
    #[doc = "Maximum possible value"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Stdipoff::Max
    }
    #[doc = "Minimum Value"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Stdipoff::Min
    }
}
#[doc = "Module identifier used to uniquely identify this IP.\n\nValue on reset: 45645"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum Moduleid {
    #[doc = "65535: Maximum possible value"]
    Max = 65535,
    #[doc = "0: Minimum value"]
    Min = 0,
}
impl From<Moduleid> for u16 {
    #[inline(always)]
    fn from(variant: Moduleid) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Moduleid {
    type Ux = u16;
}
impl crate::IsEnum for Moduleid {}
#[doc = "Field `MODULEID` reader - Module identifier used to uniquely identify this IP."]
pub type ModuleidR = crate::FieldReader<Moduleid>;
impl ModuleidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Moduleid> {
        match self.bits {
            65535 => Some(Moduleid::Max),
            0 => Some(Moduleid::Min),
            _ => None,
        }
    }
    #[doc = "Maximum possible value"]
    #[inline(always)]
    pub fn is_max(&self) -> bool {
        *self == Moduleid::Max
    }
    #[doc = "Minimum value"]
    #[inline(always)]
    pub fn is_min(&self) -> bool {
        *self == Moduleid::Min
    }
}
impl R {
    #[doc = "Bits 0:3 - Minor revision of IP (0-15)."]
    #[inline(always)]
    pub fn minrev(&self) -> MinrevR {
        MinrevR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Major revision of IP (0-15)."]
    #[inline(always)]
    pub fn majrev(&self) -> MajrevR {
        MajrevR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - IP Instance ID number. If multiple instances of IP exist in the device, this field can identify the instance number (0-15)."]
    #[inline(always)]
    pub fn instidx(&self) -> InstidxR {
        InstidxR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Standard IP MMR block offset. Standard IP MMRs are the set of from aggregated IRQ registers till DTB. 0: Standard IP MMRs do not exist 0x1-0xF: Standard IP MMRs begin at offset of (64*STDIPOFF from the base IP address) 0: STDIP MMRs do not exist 0x1-0xF: These MMRs begin at offset 64*STDIPOFF from IP base address"]
    #[inline(always)]
    pub fn stdipoff(&self) -> StdipoffR {
        StdipoffR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Module identifier used to uniquely identify this IP."]
    #[inline(always)]
    pub fn moduleid(&self) -> ModuleidR {
        ModuleidR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescSpec;
impl crate::RegisterSpec for DescSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`desc::R`](R) reader structure"]
impl crate::Readable for DescSpec {}
#[doc = "`reset()` method sets DESC to value 0xb24d_1010"]
impl crate::Resettable for DescSpec {
    const RESET_VALUE: u32 = 0xb24d_1010;
}
