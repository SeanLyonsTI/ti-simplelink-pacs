#[doc = "Register `DESC` reader"]
pub type R = crate::R<DescSpec>;
#[doc = "Field `MINREV` reader - Minor revision of IP 0-15 (typically revision is 1.0 for a verified new IP)"]
pub type MinrevR = crate::FieldReader;
#[doc = "Field `MAJREV` reader - Major revision of IP 0-15"]
pub type MajrevR = crate::FieldReader;
#[doc = "Field `INSTIDX` reader - If multiple instances of IP exists in SOC, this field can identify the instance number 0-15"]
pub type InstidxR = crate::FieldReader;
#[doc = "Field `STDIPOFF` reader - 64 B standard IP MMR block (beginning with aggregated IRQ registers) 0: STDIP MMRs do not exist 1:15: These MMRs begin at offset 64*STDIPOFF from IP base address"]
pub type StdipoffR = crate::FieldReader;
#[doc = "Field `MODID` reader - Module identifier MODID\\[15:0\\]. Used to uniquely identify this IP."]
pub type ModidR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:3 - Minor revision of IP 0-15 (typically revision is 1.0 for a verified new IP)"]
    #[inline(always)]
    pub fn minrev(&self) -> MinrevR {
        MinrevR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Major revision of IP 0-15"]
    #[inline(always)]
    pub fn majrev(&self) -> MajrevR {
        MajrevR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - If multiple instances of IP exists in SOC, this field can identify the instance number 0-15"]
    #[inline(always)]
    pub fn instidx(&self) -> InstidxR {
        InstidxR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - 64 B standard IP MMR block (beginning with aggregated IRQ registers) 0: STDIP MMRs do not exist 1:15: These MMRs begin at offset 64*STDIPOFF from IP base address"]
    #[inline(always)]
    pub fn stdipoff(&self) -> StdipoffR {
        StdipoffR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Module identifier MODID\\[15:0\\]. Used to uniquely identify this IP."]
    #[inline(always)]
    pub fn modid(&self) -> ModidR {
        ModidR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "Description Shows module version and module ID\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescSpec;
impl crate::RegisterSpec for DescSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`desc::R`](R) reader structure"]
impl crate::Readable for DescSpec {}
#[doc = "`reset()` method sets DESC to value 0xc64f_0000"]
impl crate::Resettable for DescSpec {
    const RESET_VALUE: u32 = 0xc64f_0000;
}
