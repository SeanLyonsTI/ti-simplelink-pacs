#[doc = "Register `STMPWSET` reader"]
pub type R = crate::R<StmpwsetSpec>;
#[doc = "Register `STMPWSET` writer"]
pub type W = crate::W<StmpwsetSpec>;
#[doc = "Field `VALUE` writer - Sets the running WCLK counter equal to the written value."]
pub type ValueW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl W {
    #[doc = "Bits 0:15 - Sets the running WCLK counter equal to the written value."]
    #[inline(always)]
    #[must_use]
    pub fn value(&mut self) -> ValueW<StmpwsetSpec> {
        ValueW::new(self, 0)
    }
}
#[doc = "This register confiures WCLK counter set operation\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`stmpwset::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`stmpwset::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct StmpwsetSpec;
impl crate::RegisterSpec for StmpwsetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`stmpwset::R`](R) reader structure"]
impl crate::Readable for StmpwsetSpec {}
#[doc = "`write(|w| ..)` method takes [`stmpwset::W`](W) writer structure"]
impl crate::Writable for StmpwsetSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets STMPWSET to value 0"]
impl crate::Resettable for StmpwsetSpec {
    const RESET_VALUE: u32 = 0;
}
