#[doc = "Register `MCANERR_SEC_ENABLE_SET` reader"]
pub type R = crate::R<McanerrSecEnableSetSpec>;
#[doc = "Register `MCANERR_SEC_ENABLE_SET` writer"]
pub type W = crate::W<McanerrSecEnableSetSpec>;
#[doc = "Field `MSGMEM_ENABLE_SET` reader - Message RAM SEC Interrupt Pending Enable Set. Writing a 1 to this bit enables the Message RAM SEC error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
pub type MsgmemEnableSetR = crate::BitReader;
#[doc = "Field `MSGMEM_ENABLE_SET` writer - Message RAM SEC Interrupt Pending Enable Set. Writing a 1 to this bit enables the Message RAM SEC error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
pub type MsgmemEnableSetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Message RAM SEC Interrupt Pending Enable Set. Writing a 1 to this bit enables the Message RAM SEC error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn msgmem_enable_set(&self) -> MsgmemEnableSetR {
        MsgmemEnableSetR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Message RAM SEC Interrupt Pending Enable Set. Writing a 1 to this bit enables the Message RAM SEC error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn msgmem_enable_set(&mut self) -> MsgmemEnableSetW<'_, McanerrSecEnableSetSpec> {
        MsgmemEnableSetW::new(self, 0)
    }
}
#[doc = "MCAN Single Error Corrected Interrupt Enable Set Register\n\nYou can [`read`](crate::Reg::read) this register and get [`mcanerr_sec_enable_set::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcanerr_sec_enable_set::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrSecEnableSetSpec;
impl crate::RegisterSpec for McanerrSecEnableSetSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_sec_enable_set::R`](R) reader structure"]
impl crate::Readable for McanerrSecEnableSetSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_sec_enable_set::W`](W) writer structure"]
impl crate::Writable for McanerrSecEnableSetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCANERR_SEC_ENABLE_SET to value 0"]
impl crate::Resettable for McanerrSecEnableSetSpec {}
