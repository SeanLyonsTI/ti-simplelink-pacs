#[doc = "Register `TXCRC` reader"]
pub type R = crate::R<TxcrcSpec>;
#[doc = "Register `TXCRC` writer"]
pub type W = crate::W<TxcrcSpec>;
#[doc = "Field `DATA` reader - CRC value"]
pub type DataR = crate::FieldReader<u16>;
#[doc = "Field `DATA` writer - CRC value"]
pub type DataW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Status to indicate if Auto CRC has been inserted into TXFIFO. This is applicable only if CTL0.AUTOCRC enable bit is set. SW should read TXCRC register to clear auto inserted CRC at the end of the transfer.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Autocrcins {
    #[doc = "1: Auto CRC inserted"]
    Ins = 1,
    #[doc = "0: Auto CRC not yet inserted"]
    Notins = 0,
}
impl From<Autocrcins> for bool {
    #[inline(always)]
    fn from(variant: Autocrcins) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `AUTOCRCINS` reader - Status to indicate if Auto CRC has been inserted into TXFIFO. This is applicable only if CTL0.AUTOCRC enable bit is set. SW should read TXCRC register to clear auto inserted CRC at the end of the transfer."]
pub type AutocrcinsR = crate::BitReader<Autocrcins>;
impl AutocrcinsR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Autocrcins {
        match self.bits {
            true => Autocrcins::Ins,
            false => Autocrcins::Notins,
        }
    }
    #[doc = "Auto CRC inserted"]
    #[inline(always)]
    pub fn is_ins(&self) -> bool {
        *self == Autocrcins::Ins
    }
    #[doc = "Auto CRC not yet inserted"]
    #[inline(always)]
    pub fn is_notins(&self) -> bool {
        *self == Autocrcins::Notins
    }
}
impl R {
    #[doc = "Bits 0:15 - CRC value"]
    #[inline(always)]
    pub fn data(&self) -> DataR {
        DataR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 31 - Status to indicate if Auto CRC has been inserted into TXFIFO. This is applicable only if CTL0.AUTOCRC enable bit is set. SW should read TXCRC register to clear auto inserted CRC at the end of the transfer."]
    #[inline(always)]
    pub fn autocrcins(&self) -> AutocrcinsR {
        AutocrcinsR::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:15 - CRC value"]
    #[inline(always)]
    #[must_use]
    pub fn data(&mut self) -> DataW<TxcrcSpec> {
        DataW::new(self, 0)
    }
}
#[doc = "Transmit CRC register. Reading this register provides the computed CRC value from the transmit side CRC unit. Reading this register or writing to this register with any value auto initializes the seed. The seed value is 0xFF when CTL0.CRCPOLY = 0 and 0xFFFF when CTL0.CRCPOLY = 1 for CCITT CRC polynomials. Bits\\[15:8\\]
are don't care when CTL0.CRCPOLY = 0.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txcrc::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`txcrc::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxcrcSpec;
impl crate::RegisterSpec for TxcrcSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txcrc::R`](R) reader structure"]
impl crate::Readable for TxcrcSpec {}
#[doc = "`write(|w| ..)` method takes [`txcrc::W`](W) writer structure"]
impl crate::Writable for TxcrcSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets TXCRC to value 0"]
impl crate::Resettable for TxcrcSpec {
    const RESET_VALUE: u32 = 0;
}
