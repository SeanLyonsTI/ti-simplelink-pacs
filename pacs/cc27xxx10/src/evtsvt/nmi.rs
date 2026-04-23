#[doc = "Register `NMI` reader"]
pub type R = crate::R<NmiSpec>;
#[doc = "Register `NMI` writer"]
pub type W = crate::W<NmiSpec>;
#[doc = "Field `SRAM_EVT_STA` reader - Read value indicates the current state of NMI flops. Writing a value of 1'b1 clears the NMI status when set."]
pub type SramEvtStaR = crate::BitReader;
#[doc = "Field `SRAM_EVT_STA` writer - Read value indicates the current state of NMI flops. Writing a value of 1'b1 clears the NMI status when set."]
pub type SramEvtStaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SRAM_EVT_SET` writer - Writing a value of 1'b1 sets the corresponding NMI status flag"]
pub type SramEvtSetW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Read value indicates the current state of NMI flops. Writing a value of 1'b1 clears the NMI status when set."]
    #[inline(always)]
    pub fn sram_evt_sta(&self) -> SramEvtStaR {
        SramEvtStaR::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Read value indicates the current state of NMI flops. Writing a value of 1'b1 clears the NMI status when set."]
    #[inline(always)]
    #[must_use]
    pub fn sram_evt_sta(&mut self) -> SramEvtStaW<NmiSpec> {
        SramEvtStaW::new(self, 0)
    }
    #[doc = "Bit 16 - Writing a value of 1'b1 sets the corresponding NMI status flag"]
    #[inline(always)]
    #[must_use]
    pub fn sram_evt_set(&mut self) -> SramEvtSetW<NmiSpec> {
        SramEvtSetW::new(self, 16)
    }
}
#[doc = "CPU NMI Interrupt Register\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`nmi::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`nmi::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NmiSpec;
impl crate::RegisterSpec for NmiSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`nmi::R`](R) reader structure"]
impl crate::Readable for NmiSpec {}
#[doc = "`write(|w| ..)` method takes [`nmi::W`](W) writer structure"]
impl crate::Writable for NmiSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets NMI to value 0"]
impl crate::Resettable for NmiSpec {
    const RESET_VALUE: u32 = 0;
}
