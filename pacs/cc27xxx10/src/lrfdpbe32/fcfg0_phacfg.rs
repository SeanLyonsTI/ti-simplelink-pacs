#[doc = "Register `FCFG0_PHACFG` reader"]
pub type R = crate::R<Fcfg0PhacfgSpec>;
#[doc = "Register `FCFG0_PHACFG` writer"]
pub type W = crate::W<Fcfg0PhacfgSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode0 {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    White = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Crc = 0,
}
impl From<Mode0> for bool {
    #[inline(always)]
    fn from(variant: Mode0) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `MODE0` reader - Internal. Only to be used through TI provided API."]
pub type Mode0R = crate::BitReader<Mode0>;
impl Mode0R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Mode0 {
        match self.bits {
            true => Mode0::White,
            false => Mode0::Crc,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_white(&self) -> bool {
        *self == Mode0::White
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_crc(&self) -> bool {
        *self == Mode0::Crc
    }
}
#[doc = "Field `MODE0` writer - Internal. Only to be used through TI provided API."]
pub type Mode0W<'a, REG> = crate::BitWriter<'a, REG, Mode0>;
impl<'a, REG> Mode0W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn white(self) -> &'a mut crate::W<REG> {
        self.variant(Mode0::White)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn crc(self) -> &'a mut crate::W<REG> {
        self.variant(Mode0::Crc)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Mode1 {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Paral = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Casc = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Indep = 0,
}
impl From<Mode1> for u8 {
    #[inline(always)]
    fn from(variant: Mode1) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Mode1 {
    type Ux = u8;
}
impl crate::IsEnum for Mode1 {}
#[doc = "Field `MODE1` reader - Internal. Only to be used through TI provided API."]
pub type Mode1R = crate::FieldReader<Mode1>;
impl Mode1R {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Mode1> {
        match self.bits {
            2 => Some(Mode1::Paral),
            1 => Some(Mode1::Casc),
            0 => Some(Mode1::Indep),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_paral(&self) -> bool {
        *self == Mode1::Paral
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_casc(&self) -> bool {
        *self == Mode1::Casc
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_indep(&self) -> bool {
        *self == Mode1::Indep
    }
}
#[doc = "Field `MODE1` writer - Internal. Only to be used through TI provided API."]
pub type Mode1W<'a, REG> = crate::FieldWriter<'a, REG, 2, Mode1>;
impl<'a, REG> Mode1W<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn paral(self) -> &'a mut crate::W<REG> {
        self.variant(Mode1::Paral)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn casc(self) -> &'a mut crate::W<REG> {
        self.variant(Mode1::Casc)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn indep(self) -> &'a mut crate::W<REG> {
        self.variant(Mode1::Indep)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxadeal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rxadeal> for bool {
    #[inline(always)]
    fn from(variant: Rxadeal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXADEAL` reader - Internal. Only to be used through TI provided API."]
pub type RxadealR = crate::BitReader<Rxadeal>;
impl RxadealR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxadeal {
        match self.bits {
            true => Rxadeal::En,
            false => Rxadeal::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxadeal::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxadeal::Dis
    }
}
#[doc = "Field `RXADEAL` writer - Internal. Only to be used through TI provided API."]
pub type RxadealW<'a, REG> = crate::BitWriter<'a, REG, Rxadeal>;
impl<'a, REG> RxadealW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxadeal::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxadeal::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxacom {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Rxacom> for bool {
    #[inline(always)]
    fn from(variant: Rxacom) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXACOM` reader - Internal. Only to be used through TI provided API."]
pub type RxacomR = crate::BitReader<Rxacom>;
impl RxacomR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxacom {
        match self.bits {
            true => Rxacom::En,
            false => Rxacom::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Rxacom::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Rxacom::Dis
    }
}
#[doc = "Field `RXACOM` writer - Internal. Only to be used through TI provided API."]
pub type RxacomW<'a, REG> = crate::BitWriter<'a, REG, Rxacom>;
impl<'a, REG> RxacomW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Rxacom::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Rxacom::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txadeal {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txadeal> for bool {
    #[inline(always)]
    fn from(variant: Txadeal) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXADEAL` reader - Internal. Only to be used through TI provided API."]
pub type TxadealR = crate::BitReader<Txadeal>;
impl TxadealR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txadeal {
        match self.bits {
            true => Txadeal::En,
            false => Txadeal::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txadeal::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txadeal::Dis
    }
}
#[doc = "Field `TXADEAL` writer - Internal. Only to be used through TI provided API."]
pub type TxadealW<'a, REG> = crate::BitWriter<'a, REG, Txadeal>;
impl<'a, REG> TxadealW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txadeal::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txadeal::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 1"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txacom {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Txacom> for bool {
    #[inline(always)]
    fn from(variant: Txacom) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXACOM` reader - Internal. Only to be used through TI provided API."]
pub type TxacomR = crate::BitReader<Txacom>;
impl TxacomR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txacom {
        match self.bits {
            true => Txacom::En,
            false => Txacom::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Txacom::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Txacom::Dis
    }
}
#[doc = "Field `TXACOM` writer - Internal. Only to be used through TI provided API."]
pub type TxacomW<'a, REG> = crate::BitWriter<'a, REG, Txacom>;
impl<'a, REG> TxacomW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Txacom::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Txacom::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rxirqmet {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Rxwrbthr = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Rxrdbthr = 0,
}
impl From<Rxirqmet> for bool {
    #[inline(always)]
    fn from(variant: Rxirqmet) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `RXIRQMET` reader - Internal. Only to be used through TI provided API."]
pub type RxirqmetR = crate::BitReader<Rxirqmet>;
impl RxirqmetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Rxirqmet {
        match self.bits {
            true => Rxirqmet::Rxwrbthr,
            false => Rxirqmet::Rxrdbthr,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxwrbthr(&self) -> bool {
        *self == Rxirqmet::Rxwrbthr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_rxrdbthr(&self) -> bool {
        *self == Rxirqmet::Rxrdbthr
    }
}
#[doc = "Field `RXIRQMET` writer - Internal. Only to be used through TI provided API."]
pub type RxirqmetW<'a, REG> = crate::BitWriter<'a, REG, Rxirqmet>;
impl<'a, REG> RxirqmetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxwrbthr(self) -> &'a mut crate::W<REG> {
        self.variant(Rxirqmet::Rxwrbthr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxrdbthr(self) -> &'a mut crate::W<REG> {
        self.variant(Rxirqmet::Rxrdbthr)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Txirqmet {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Txrdbthr = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Txwrbthr = 0,
}
impl From<Txirqmet> for bool {
    #[inline(always)]
    fn from(variant: Txirqmet) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `TXIRQMET` reader - Internal. Only to be used through TI provided API."]
pub type TxirqmetR = crate::BitReader<Txirqmet>;
impl TxirqmetR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Txirqmet {
        match self.bits {
            true => Txirqmet::Txrdbthr,
            false => Txirqmet::Txwrbthr,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txrdbthr(&self) -> bool {
        *self == Txirqmet::Txrdbthr
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_txwrbthr(&self) -> bool {
        *self == Txirqmet::Txwrbthr
    }
}
#[doc = "Field `TXIRQMET` writer - Internal. Only to be used through TI provided API."]
pub type TxirqmetW<'a, REG> = crate::BitWriter<'a, REG, Txirqmet>;
impl<'a, REG> TxirqmetW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txrdbthr(self) -> &'a mut crate::W<REG> {
        self.variant(Txirqmet::Txrdbthr)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txwrbthr(self) -> &'a mut crate::W<REG> {
        self.variant(Txirqmet::Txwrbthr)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode0(&self) -> Mode0R {
        Mode0R::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mode1(&self) -> Mode1R {
        Mode1R::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxadeal(&self) -> RxadealR {
        RxadealR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxacom(&self) -> RxacomR {
        RxacomR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txadeal(&self) -> TxadealR {
        TxadealR::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txacom(&self) -> TxacomR {
        TxacomR::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxirqmet(&self) -> RxirqmetR {
        RxirqmetR::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txirqmet(&self) -> TxirqmetR {
        TxirqmetR::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode0(&mut self) -> Mode0W<Fcfg0PhacfgSpec> {
        Mode0W::new(self, 0)
    }
    #[doc = "Bits 1:2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn mode1(&mut self) -> Mode1W<Fcfg0PhacfgSpec> {
        Mode1W::new(self, 1)
    }
    #[doc = "Bit 16 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxadeal(&mut self) -> RxadealW<Fcfg0PhacfgSpec> {
        RxadealW::new(self, 16)
    }
    #[doc = "Bit 17 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxacom(&mut self) -> RxacomW<Fcfg0PhacfgSpec> {
        RxacomW::new(self, 17)
    }
    #[doc = "Bit 20 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txadeal(&mut self) -> TxadealW<Fcfg0PhacfgSpec> {
        TxadealW::new(self, 20)
    }
    #[doc = "Bit 21 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txacom(&mut self) -> TxacomW<Fcfg0PhacfgSpec> {
        TxacomW::new(self, 21)
    }
    #[doc = "Bit 22 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxirqmet(&mut self) -> RxirqmetW<Fcfg0PhacfgSpec> {
        RxirqmetW::new(self, 22)
    }
    #[doc = "Bit 23 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txirqmet(&mut self) -> TxirqmetW<Fcfg0PhacfgSpec> {
        TxirqmetW::new(self, 23)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg0_phacfg::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg0_phacfg::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg0PhacfgSpec;
impl crate::RegisterSpec for Fcfg0PhacfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg0_phacfg::R`](R) reader structure"]
impl crate::Readable for Fcfg0PhacfgSpec {}
#[doc = "`write(|w| ..)` method takes [`fcfg0_phacfg::W`](W) writer structure"]
impl crate::Writable for Fcfg0PhacfgSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG0_PHACFG to value 0x0021_0000"]
impl crate::Resettable for Fcfg0PhacfgSpec {
    const RESET_VALUE: u32 = 0x0021_0000;
}
