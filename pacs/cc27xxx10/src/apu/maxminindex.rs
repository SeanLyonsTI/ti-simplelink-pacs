#[doc = "Register `MAXMININDEX` reader"]
pub type R = crate::R<MaxminindexSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:9 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x03ff) as u16)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`maxminindex::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MaxminindexSpec;
impl crate::RegisterSpec for MaxminindexSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`maxminindex::R`](R) reader structure"]
impl crate::Readable for MaxminindexSpec {}
#[doc = "`reset()` method sets MAXMININDEX to value 0"]
impl crate::Resettable for MaxminindexSpec {
    const RESET_VALUE: u32 = 0;
}
