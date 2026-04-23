#[doc = "Register `MDMFSTA_MDMFCFG` reader"]
pub type R = crate::R<MdmfstaMdmfcfgSpec>;
#[doc = "Register `MDMFSTA_MDMFCFG` writer"]
pub type W = crate::W<MdmfstaMdmfcfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Aemptythr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Aemptythr> for u8 {
    #[inline(always)]
    fn from(variant: Aemptythr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Aemptythr {
    type Ux = u8;
}
impl crate::IsEnum for Aemptythr {}
#[doc = "Field `AEMPTYTHR` reader - Internal. Only to be used through TI provided API."]
pub type AemptythrR = crate::FieldReader<Aemptythr>;
impl AemptythrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Aemptythr> {
        match self.bits {
            255 => Some(Aemptythr::Allones),
            0 => Some(Aemptythr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Aemptythr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Aemptythr::Allzeros
    }
}
#[doc = "Field `AEMPTYTHR` writer - Internal. Only to be used through TI provided API."]
pub type AemptythrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Aemptythr>;
impl<'a, REG> AemptythrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Aemptythr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Aemptythr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Afullthr {
    #[doc = "255: Internal. Only to be used through TI provided API."]
    Allones = 255,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Allzeros = 0,
}
impl From<Afullthr> for u8 {
    #[inline(always)]
    fn from(variant: Afullthr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Afullthr {
    type Ux = u8;
}
impl crate::IsEnum for Afullthr {}
#[doc = "Field `AFULLTHR` reader - Internal. Only to be used through TI provided API."]
pub type AfullthrR = crate::FieldReader<Afullthr>;
impl AfullthrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Afullthr> {
        match self.bits {
            255 => Some(Afullthr::Allones),
            0 => Some(Afullthr::Allzeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allones(&self) -> bool {
        *self == Afullthr::Allones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_allzeros(&self) -> bool {
        *self == Afullthr::Allzeros
    }
}
#[doc = "Field `AFULLTHR` writer - Internal. Only to be used through TI provided API."]
pub type AfullthrW<'a, REG> = crate::FieldWriter<'a, REG, 8, Afullthr>;
impl<'a, REG> AfullthrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allones(self) -> &'a mut crate::W<REG> {
        self.variant(Afullthr::Allones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn allzeros(self) -> &'a mut crate::W<REG> {
        self.variant(Afullthr::Allzeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txready {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Txready> for bool {
    #[inline(always)]
    fn from(variant: Txready) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXREADY` reader - Internal. Only to be used through TI provided API."]
pub type TxreadyR = crate::BitReader<Txready>;
impl TxreadyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txready {
        match self.bits {
            true => Txready::One,
            false => Txready::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Txready::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Txready::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxvalid {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Rxvalid> for bool {
    #[inline(always)]
    fn from(variant: Rxvalid) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXVALID` reader - Internal. Only to be used through TI provided API."]
pub type RxvalidR = crate::BitReader<Rxvalid>;
impl RxvalidR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxvalid {
        match self.bits {
            true => Rxvalid::One,
            false => Rxvalid::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Rxvalid::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Rxvalid::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Unfl> for bool {
    #[inline(always)]
    fn from(variant: Unfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `UNFL` reader - Internal. Only to be used through TI provided API."]
pub type UnflR = crate::BitReader<Unfl>;
impl UnflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Unfl {
        match self.bits {
            true => Unfl::One,
            false => Unfl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Unfl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Unfl::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Almostempty {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Almostempty> for bool {
    #[inline(always)]
    fn from(variant: Almostempty) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ALMOSTEMPTY` reader - Internal. Only to be used through TI provided API."]
pub type AlmostemptyR = crate::BitReader<Almostempty>;
impl AlmostemptyR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Almostempty {
        match self.bits {
            true => Almostempty::One,
            false => Almostempty::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Almostempty::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Almostempty::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Almostfull {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Almostfull> for bool {
    #[inline(always)]
    fn from(variant: Almostfull) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `ALMOSTFULL` reader - Internal. Only to be used through TI provided API."]
pub type AlmostfullR = crate::BitReader<Almostfull>;
impl AlmostfullR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Almostfull {
        match self.bits {
            true => Almostfull::One,
            false => Almostfull::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Almostfull::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Almostfull::Zero
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ovfl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    One = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zero = 0,
}
impl From<Ovfl> for bool {
    #[inline(always)]
    fn from(variant: Ovfl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `OVFL` reader - Internal. Only to be used through TI provided API."]
pub type OvflR = crate::BitReader<Ovfl>;
impl OvflR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ovfl {
        match self.bits {
            true => Ovfl::One,
            false => Ovfl::Zero,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_one(&self) -> bool {
        *self == Ovfl::One
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zero(&self) -> bool {
        *self == Ovfl::Zero
    }
}
impl R {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn aemptythr(&self) -> AemptythrR {
        AemptythrR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn afullthr(&self) -> AfullthrR {
        AfullthrR::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txready(&self) -> TxreadyR {
        TxreadyR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxvalid(&self) -> RxvalidR {
        RxvalidR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn unfl(&self) -> UnflR {
        UnflR::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn almostempty(&self) -> AlmostemptyR {
        AlmostemptyR::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn almostfull(&self) -> AlmostfullR {
        AlmostfullR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ovfl(&self) -> OvflR {
        OvflR::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Bits 0:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn aemptythr(&mut self) -> AemptythrW<MdmfstaMdmfcfgSpec> {
        AemptythrW::new(self, 0)
    }
    #[doc = "Bits 8:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn afullthr(&mut self) -> AfullthrW<MdmfstaMdmfcfgSpec> {
        AfullthrW::new(self, 8)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`mdmfsta_mdmfcfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`mdmfsta_mdmfcfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct MdmfstaMdmfcfgSpec;
impl crate::RegisterSpec for MdmfstaMdmfcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`mdmfsta_mdmfcfg::R`](R) reader structure"]
impl crate::Readable for MdmfstaMdmfcfgSpec {}
#[doc = "`write(|w| ..)` method takes [`mdmfsta_mdmfcfg::W`](W) writer structure"]
impl crate::Writable for MdmfstaMdmfcfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets MDMFSTA_MDMFCFG to value 0"]
impl crate::Resettable for MdmfstaMdmfcfgSpec {
    const RESET_VALUE: u32 = 0;
}
