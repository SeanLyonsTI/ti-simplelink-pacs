#[doc = "Register `DESC` reader"]
pub type R = crate::R<DescSpec>;
#[doc = "Field `MINREV` reader - Minor revision"]
pub type MinrevR = crate::FieldReader;
#[doc = "Field `MAJREV` reader - Major revision"]
pub type MajrevR = crate::FieldReader;
#[doc = "Field `STDIPOFF` reader - Standard IP MMR block offset"]
pub type StdipoffR = crate::FieldReader;
#[doc = "Field `MODID` reader - Module identifier"]
pub type ModidR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:3 - Minor revision"]
    #[inline(always)]
    pub fn minrev(&self) -> MinrevR {
        MinrevR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - Major revision"]
    #[inline(always)]
    pub fn majrev(&self) -> MajrevR {
        MajrevR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 12:15 - Standard IP MMR block offset"]
    #[inline(always)]
    pub fn stdipoff(&self) -> StdipoffR {
        StdipoffR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:31 - Module identifier"]
    #[inline(always)]
    pub fn modid(&self) -> ModidR {
        ModidR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[doc = "IP Description\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`desc::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DescSpec;
impl crate::RegisterSpec for DescSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`desc::R`](R) reader structure"]
impl crate::Readable for DescSpec {}
#[doc = "`reset()` method sets DESC to value 0x784e_1000"]
impl crate::Resettable for DescSpec {
    const RESET_VALUE: u32 = 0x784e_1000;
}
