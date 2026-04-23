#[doc = "Register `LSEMSRCA` reader"]
pub type R = crate::R<LsemsrcaSpec>;
#[doc = "Register `LSEMSRCA` writer"]
pub type W = crate::W<LsemsrcaSpec>;
#[doc = "Field `VAL` reader - Internal. Only to be used through TI provided API."]
pub type ValR = crate::FieldReader<u16>;
#[doc = "Field `VAL` writer - Internal. Only to be used through TI provided API."]
pub type ValW<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
impl R {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn val(&self) -> ValR {
        ValR::new((self.bits & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Bits 0:10 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn val(&mut self) -> ValW<LsemsrcaSpec> {
        ValW::new(self, 0)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`lsemsrca::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`lsemsrca::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct LsemsrcaSpec;
impl crate::RegisterSpec for LsemsrcaSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`lsemsrca::R`](R) reader structure"]
impl crate::Readable for LsemsrcaSpec {}
#[doc = "`write(|w| ..)` method takes [`lsemsrca::W`](W) writer structure"]
impl crate::Writable for LsemsrcaSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets LSEMSRCA to value 0"]
impl crate::Resettable for LsemsrcaSpec {
    const RESET_VALUE: u32 = 0;
}
