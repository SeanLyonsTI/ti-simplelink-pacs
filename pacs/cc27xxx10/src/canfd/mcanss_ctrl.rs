#[doc = "Register `MCANSS_CTRL` reader"]
pub type R = crate::R<McanssCtrlSpec>;
#[doc = "Register `MCANSS_CTRL` writer"]
pub type W = crate::W<McanssCtrlSpec>;
#[doc = "Field `DBGSUSP_FREE` reader - Debug Suspend Free Bit. Enables debug suspend. 0 Disable debug suspend 1 Enable debug suspend"]
pub type DbgsuspFreeR = crate::BitReader;
#[doc = "Field `DBGSUSP_FREE` writer - Debug Suspend Free Bit. Enables debug suspend. 0 Disable debug suspend 1 Enable debug suspend"]
pub type DbgsuspFreeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WAKEUPREQEN` reader - Wakeup Request Enable. Enables the MCANSS to wakeup on CAN RXD activity. 0 Disable wakeup request 1 Enables wakeup request"]
pub type WakeupreqenR = crate::BitReader;
#[doc = "Field `WAKEUPREQEN` writer - Wakeup Request Enable. Enables the MCANSS to wakeup on CAN RXD activity. 0 Disable wakeup request 1 Enables wakeup request"]
pub type WakeupreqenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AUTOWAKEUP` reader - Automatic Wakeup Enable. Enables the MCANSS to automatically clear the MCAN CCCR.INIT bit, fully waking the MCAN up, on an enabled wakeup request. 0 Disable the automatic write to CCCR.INIT 1 Enable the automatic write to CCCR.INIT"]
pub type AutowakeupR = crate::BitReader;
#[doc = "Field `AUTOWAKEUP` writer - Automatic Wakeup Enable. Enables the MCANSS to automatically clear the MCAN CCCR.INIT bit, fully waking the MCAN up, on an enabled wakeup request. 0 Disable the automatic write to CCCR.INIT 1 Enable the automatic write to CCCR.INIT"]
pub type AutowakeupW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EXT_TS_CNTR_EN` reader - External Timestamp Counter Enable. When disabled, the counter is reset back to zero.While enabled, the counter keeps incrementing. 0 External timestamp counter disabled 1 External timestamp counter enabled"]
pub type ExtTsCntrEnR = crate::BitReader;
#[doc = "Field `EXT_TS_CNTR_EN` writer - External Timestamp Counter Enable. When disabled, the counter is reset back to zero.While enabled, the counter keeps incrementing. 0 External timestamp counter disabled 1 External timestamp counter enabled"]
pub type ExtTsCntrEnW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 3 - Debug Suspend Free Bit. Enables debug suspend. 0 Disable debug suspend 1 Enable debug suspend"]
    #[inline(always)]
    pub fn dbgsusp_free(&self) -> DbgsuspFreeR {
        DbgsuspFreeR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - Wakeup Request Enable. Enables the MCANSS to wakeup on CAN RXD activity. 0 Disable wakeup request 1 Enables wakeup request"]
    #[inline(always)]
    pub fn wakeupreqen(&self) -> WakeupreqenR {
        WakeupreqenR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Automatic Wakeup Enable. Enables the MCANSS to automatically clear the MCAN CCCR.INIT bit, fully waking the MCAN up, on an enabled wakeup request. 0 Disable the automatic write to CCCR.INIT 1 Enable the automatic write to CCCR.INIT"]
    #[inline(always)]
    pub fn autowakeup(&self) -> AutowakeupR {
        AutowakeupR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - External Timestamp Counter Enable. When disabled, the counter is reset back to zero.While enabled, the counter keeps incrementing. 0 External timestamp counter disabled 1 External timestamp counter enabled"]
    #[inline(always)]
    pub fn ext_ts_cntr_en(&self) -> ExtTsCntrEnR {
        ExtTsCntrEnR::new(((self.bits >> 6) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 3 - Debug Suspend Free Bit. Enables debug suspend. 0 Disable debug suspend 1 Enable debug suspend"]
    #[inline(always)]
    #[must_use]
    pub fn dbgsusp_free(&mut self) -> DbgsuspFreeW<McanssCtrlSpec> {
        DbgsuspFreeW::new(self, 3)
    }
    #[doc = "Bit 4 - Wakeup Request Enable. Enables the MCANSS to wakeup on CAN RXD activity. 0 Disable wakeup request 1 Enables wakeup request"]
    #[inline(always)]
    #[must_use]
    pub fn wakeupreqen(&mut self) -> WakeupreqenW<McanssCtrlSpec> {
        WakeupreqenW::new(self, 4)
    }
    #[doc = "Bit 5 - Automatic Wakeup Enable. Enables the MCANSS to automatically clear the MCAN CCCR.INIT bit, fully waking the MCAN up, on an enabled wakeup request. 0 Disable the automatic write to CCCR.INIT 1 Enable the automatic write to CCCR.INIT"]
    #[inline(always)]
    #[must_use]
    pub fn autowakeup(&mut self) -> AutowakeupW<McanssCtrlSpec> {
        AutowakeupW::new(self, 5)
    }
    #[doc = "Bit 6 - External Timestamp Counter Enable. When disabled, the counter is reset back to zero.While enabled, the counter keeps incrementing. 0 External timestamp counter disabled 1 External timestamp counter enabled"]
    #[inline(always)]
    #[must_use]
    pub fn ext_ts_cntr_en(&mut self) -> ExtTsCntrEnW<McanssCtrlSpec> {
        ExtTsCntrEnW::new(self, 6)
    }
}
#[doc = "MCAN Subsystem Control Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mcanss_ctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mcanss_ctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanssCtrlSpec;
impl crate::RegisterSpec for McanssCtrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcanss_ctrl::R`](R) reader structure"]
impl crate::Readable for McanssCtrlSpec {}
#[doc = "`write(|w| ..)` method takes [`mcanss_ctrl::W`](W) writer structure"]
impl crate::Writable for McanssCtrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MCANSS_CTRL to value 0x08"]
impl crate::Resettable for McanssCtrlSpec {
    const RESET_VALUE: u32 = 0x08;
}
