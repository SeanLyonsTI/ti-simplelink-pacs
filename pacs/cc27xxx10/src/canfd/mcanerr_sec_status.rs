#[doc = "Register `MCANERR_SEC_STATUS` reader"]
pub type R = crate::R<McanerrSecStatusSpec>;
#[doc = "Register `MCANERR_SEC_STATUS` writer"]
pub type W = crate::W<McanerrSecStatusSpec>;
#[doc = "Field `MSGMEM_PEND` reader - Message RAM SEC Interrupt Pending 0 No SEC interrupt is pending 1 SEC interrupt is pending"]
pub type MsgmemPendR = crate::BitReader;
#[doc = "Field `MSGMEM_PEND` writer - Message RAM SEC Interrupt Pending 0 No SEC interrupt is pending 1 SEC interrupt is pending"]
pub type MsgmemPendW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Message RAM SEC Interrupt Pending 0 No SEC interrupt is pending 1 SEC interrupt is pending"]
    #[inline(always)]
    pub fn msgmem_pend(&self) -> MsgmemPendR {
        MsgmemPendR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Message RAM SEC Interrupt Pending 0 No SEC interrupt is pending 1 SEC interrupt is pending"]
    #[inline(always)]
    pub fn msgmem_pend(&mut self) -> MsgmemPendW<'_, McanerrSecStatusSpec> {
        MsgmemPendW::new(self, 0)
    }
}
#[doc = "MCAN Single Error Corrected Interrupt Status Register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcanerr_sec_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcanerr_sec_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrSecStatusSpec;
impl crate::RegisterSpec for McanerrSecStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_sec_status::R`](R) reader structure"]
impl crate::Readable for McanerrSecStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_sec_status::W`](W) writer structure"]
impl crate::Writable for McanerrSecStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCANERR_SEC_STATUS to value 0"]
impl crate::Resettable for McanerrSecStatusSpec {}
