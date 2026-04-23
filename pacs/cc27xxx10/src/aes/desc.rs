#[doc = "Register `DESC` reader"]
pub type R = crate::R<DescSpec>;
#[doc = "Field `MINREV` reader - Minor Revision of IP(0-15)"]
pub type MinrevR = crate::FieldReader;
#[doc = "Field `MAJREV` reader - Major revision of IP (0-15)"]
pub type MajrevR = crate::FieldReader;
#[doc = "Field `INSTIDX` reader - IP Instance ID number If multiple instances of IP exist in the device, this field can identify the instance number (0-15)."]
pub type InstidxR = crate::FieldReader;
#[doc = "Field `STDIPOFF` reader - Standard IP MMR block offset Standard IP MMRs are the set from aggregated IRQ registers till DTB. 0: Standard IP MMRs do not exist. 0x1-0xF: Standard IP MMRs begin at offset of 64*STDIPOFF from the base IP address."]
pub type StdipoffR = crate::FieldReader;
#[doc = "Field `MODID` reader - Module Identifier This register is used to uniquely identify this IP."]
pub type ModidR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:3 - Minor Revision of IP(0-15)"]
    #[inline(always)]
    pub fn minrev(&self) -> MinrevR {
        MinrevR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Major revision of IP (0-15)"]
    #[inline(always)]
    pub fn majrev(&self) -> MajrevR {
        MajrevR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - IP Instance ID number If multiple instances of IP exist in the device, this field can identify the instance number (0-15)."]
    #[inline(always)]
    pub fn instidx(&self) -> InstidxR {
        InstidxR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Standard IP MMR block offset Standard IP MMRs are the set from aggregated IRQ registers till DTB. 0: Standard IP MMRs do not exist. 0x1-0xF: Standard IP MMRs begin at offset of 64*STDIPOFF from the base IP address."]
    #[inline(always)]
    pub fn stdipoff(&self) -> StdipoffR {
        StdipoffR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Module Identifier This register is used to uniquely identify this IP."]
    #[inline(always)]
    pub fn modid(&self) -> ModidR {
        ModidR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Description Register. This register provides IP module ID, revision information, instance index and standard MMR registers offset.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescSpec;
impl crate::RegisterSpec for DescSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`desc::R`](R) reader structure"]
impl crate::Readable for DescSpec {}
#[doc = "`reset()` method sets DESC to value 0x6b42_4010"]
impl crate::Resettable for DescSpec {
    const RESET_VALUE: u32 = 0x6b42_4010;
}
