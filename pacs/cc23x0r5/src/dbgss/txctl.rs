#[doc = "Register `TXCTL` reader"]
pub type R = crate::R<TxctlSpec>;
#[doc = "Indicates whether the host has written a word to the TXD register, which can be read by the device: TXDSTA is automatically set upon write to TXD register in SECAP and automatically gets cleared upon read from TXD\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txdsta {
    #[doc = "1: The TXD register contains a new SACI parameter word from the host, which can be read by the device."]
    Full = 1,
    #[doc = "0: The TXD register does not contain a new SACI parameter word from the host, and should not be read by the device."]
    Empty = 0,
}
impl From<Txdsta> for bool {
    #[inline(always)]
    fn from(variant: Txdsta) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXDSTA` reader - Indicates whether the host has written a word to the TXD register, which can be read by the device: TXDSTA is automatically set upon write to TXD register in SECAP and automatically gets cleared upon read from TXD"]
pub type TxdstaR = crate::BitReader<Txdsta>;
impl TxdstaR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txdsta {
        match self.bits {
            true => Txdsta::Full,
            false => Txdsta::Empty,
        }
    }
    #[doc = "The TXD register contains a new SACI parameter word from the host, which can be read by the device."]
    #[inline(always)]
    pub fn is_full(&self) -> bool {
        *self == Txdsta::Full
    }
    #[doc = "The TXD register does not contain a new SACI parameter word from the host, and should not be read by the device."]
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        *self == Txdsta::Empty
    }
}
#[doc = "Field `FLAGS` reader - Software defined flags that are used by the SACI protocol (host to device)."]
pub type FlagsR = crate::FieldReader;
impl R {
    #[doc = "Bit 0 - Indicates whether the host has written a word to the TXD register, which can be read by the device: TXDSTA is automatically set upon write to TXD register in SECAP and automatically gets cleared upon read from TXD"]
    #[inline(always)]
    pub fn txdsta(&self) -> TxdstaR {
        TxdstaR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:7 - Software defined flags that are used by the SACI protocol (host to device)."]
    #[inline(always)]
    pub fn flags(&self) -> FlagsR {
        FlagsR::new(((self.bits >> 1) & 0x7f) as u8)
    }
}
#[doc = "Transmit control register. This register contains status of the TXD register (full/empty), and also software defined flags that are used by the SACI protocol. The host (SWD interface) can write the FLAGS field of the TXCTL register. The host (SWD interface) can read the TXCTL register. The device (boot code) can only read the TXCTL register.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`txctl::R`](R).  See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct TxctlSpec;
impl crate::RegisterSpec for TxctlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`txctl::R`](R) reader structure"]
impl crate::Readable for TxctlSpec {}
#[doc = "`reset()` method sets TXCTL to value 0"]
impl crate::Resettable for TxctlSpec {
    const RESET_VALUE: u32 = 0;
}
