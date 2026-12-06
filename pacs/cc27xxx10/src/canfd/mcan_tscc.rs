#[doc = "Register `MCAN_TSCC` reader"]
pub type R = crate::R<McanTsccSpec>;
#[doc = "Register `MCAN_TSCC` writer"]
pub type W = crate::W<McanTsccSpec>;
#[doc = "Field `TSS` reader - Timestamp Select 00 Timestamp counter value always 0x0000 01 Timestamp counter value incremented according to TCP 10 External timestamp counter value used 11 Same as \"00\" Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type TssR = crate::FieldReader;
#[doc = "Field `TSS` writer - Timestamp Select 00 Timestamp counter value always 0x0000 01 Timestamp counter value incremented according to TCP 10 External timestamp counter value used 11 Same as \"00\" Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type TssW<'a, REG> = crate::FieldWriter<'a, REG, 2>;
#[doc = "Field `TCP` reader - Timestamp Counter Prescaler. Configures the timestamp and timeout counters time unit in multiples of CAN bit times. Valid values are 0 to 15. The actual interpretation by the hardware of this value is such that one more than the value programmed here is used. Note: With CAN FD an external counter is required for timestamp generation (TSS = \"10\"). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type TcpR = crate::FieldReader;
#[doc = "Field `TCP` writer - Timestamp Counter Prescaler. Configures the timestamp and timeout counters time unit in multiples of CAN bit times. Valid values are 0 to 15. The actual interpretation by the hardware of this value is such that one more than the value programmed here is used. Note: With CAN FD an external counter is required for timestamp generation (TSS = \"10\"). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
pub type TcpW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:1 - Timestamp Select 00 Timestamp counter value always 0x0000 01 Timestamp counter value incremented according to TCP 10 External timestamp counter value used 11 Same as \"00\" Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    pub fn tss(&self) -> TssR {
        TssR::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 16:19 - Timestamp Counter Prescaler. Configures the timestamp and timeout counters time unit in multiples of CAN bit times. Valid values are 0 to 15. The actual interpretation by the hardware of this value is such that one more than the value programmed here is used. Note: With CAN FD an external counter is required for timestamp generation (TSS = \"10\"). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    pub fn tcp(&self) -> TcpR {
        TcpR::new(((self.bits >> 16) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Bits 0:1 - Timestamp Select 00 Timestamp counter value always 0x0000 01 Timestamp counter value incremented according to TCP 10 External timestamp counter value used 11 Same as \"00\" Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    pub fn tss(&mut self) -> TssW<'_, McanTsccSpec> {
        TssW::new(self, 0)
    }
    #[doc = "Bits 16:19 - Timestamp Counter Prescaler. Configures the timestamp and timeout counters time unit in multiples of CAN bit times. Valid values are 0 to 15. The actual interpretation by the hardware of this value is such that one more than the value programmed here is used. Note: With CAN FD an external counter is required for timestamp generation (TSS = \"10\"). Qualified Write is possible only with CCCR.CCE='1' and CCCR.INIT='1'."]
    #[inline(always)]
    pub fn tcp(&mut self) -> TcpW<'_, McanTsccSpec> {
        TcpW::new(self, 16)
    }
}
#[doc = "MCAN Timestamp Counter Configuration\n\nYou can [`read`](crate::Reg::read) this register and get [`mcan_tscc::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`mcan_tscc::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct McanTsccSpec;
impl crate::RegisterSpec for McanTsccSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mcan_tscc::R`](R) reader structure"]
impl crate::Readable for McanTsccSpec {}
#[doc = "`write(|w| ..)` method takes [`mcan_tscc::W`](W) writer structure"]
impl crate::Writable for McanTsccSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets MCAN_TSCC to value 0"]
impl crate::Resettable for McanTsccSpec {}
