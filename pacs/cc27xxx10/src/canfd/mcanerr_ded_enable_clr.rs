#[doc = "Register `MCANERR_DED_ENABLE_CLR` reader"]
pub type R = crate::R<McanerrDedEnableClrSpec>;
#[doc = "Register `MCANERR_DED_ENABLE_CLR` writer"]
pub type W = crate::W<McanerrDedEnableClrSpec>;
#[doc = "Field `MSGMEM_ENABLE_CLR` reader - Message RAM DED Interrupt Pending Enable Clear. Writing a 1 to this bit disables the Message RAM DED error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
pub type MsgmemEnableClrR = crate::BitReader;
#[doc = "Field `MSGMEM_ENABLE_CLR` writer - Message RAM DED Interrupt Pending Enable Clear. Writing a 1 to this bit disables the Message RAM DED error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
pub type MsgmemEnableClrW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Message RAM DED Interrupt Pending Enable Clear. Writing a 1 to this bit disables the Message RAM DED error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    pub fn msgmem_enable_clr(&self) -> MsgmemEnableClrR {
        MsgmemEnableClrR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Message RAM DED Interrupt Pending Enable Clear. Writing a 1 to this bit disables the Message RAM DED error interrupts. Writing a 0 has no effect. Reads return the corresponding enable bit's current value."]
    #[inline(always)]
    #[must_use]
    pub fn msgmem_enable_clr(&mut self) -> MsgmemEnableClrW<McanerrDedEnableClrSpec> {
        MsgmemEnableClrW::new(self, 0)
    }
}
#[doc = "MCAN Double Error Detected Interrupt Enable Clear Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanerr_ded_enable_clr::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanerr_ded_enable_clr::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanerrDedEnableClrSpec;
impl crate::RegisterSpec for McanerrDedEnableClrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanerr_ded_enable_clr::R`](R) reader structure"]
impl crate::Readable for McanerrDedEnableClrSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanerr_ded_enable_clr::W`](W) writer structure"]
impl crate::Writable for McanerrDedEnableClrSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANERR_DED_ENABLE_CLR to value 0"]
impl crate::Resettable for McanerrDedEnableClrSpec {
    const RESET_VALUE: u32 = 0;
}
