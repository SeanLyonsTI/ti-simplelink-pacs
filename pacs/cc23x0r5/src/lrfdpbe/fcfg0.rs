#[doc = "Register `FCFG0` reader"]
pub type R = crate::R<Fcfg0Spec>;
#[doc = "Register `FCFG0` writer"]
pub type W = crate::W<Fcfg0Spec>;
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
    pub fn rxadeal(&self) -> RxadealR {
        RxadealR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxacom(&self) -> RxacomR {
        RxacomR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txadeal(&self) -> TxadealR {
        TxadealR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txacom(&self) -> TxacomR {
        TxacomR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn rxirqmet(&self) -> RxirqmetR {
        RxirqmetR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn txirqmet(&self) -> TxirqmetR {
        TxirqmetR::new(((self.bits >> 7) & 1) != 0)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxadeal(&mut self) -> RxadealW<Fcfg0Spec> {
        RxadealW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxacom(&mut self) -> RxacomW<Fcfg0Spec> {
        RxacomW::new(self, 1)
    }
    #[doc = "Bit 4 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txadeal(&mut self) -> TxadealW<Fcfg0Spec> {
        TxadealW::new(self, 4)
    }
    #[doc = "Bit 5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txacom(&mut self) -> TxacomW<Fcfg0Spec> {
        TxacomW::new(self, 5)
    }
    #[doc = "Bit 6 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn rxirqmet(&mut self) -> RxirqmetW<Fcfg0Spec> {
        RxirqmetW::new(self, 6)
    }
    #[doc = "Bit 7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn txirqmet(&mut self) -> TxirqmetW<Fcfg0Spec> {
        TxirqmetW::new(self, 7)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fcfg0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fcfg0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Fcfg0Spec;
impl crate::RegisterSpec for Fcfg0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fcfg0::R`](R) reader structure"]
impl crate::Readable for Fcfg0Spec {}
#[doc = "`write(|w| ..)` method takes [`fcfg0::W`](W) writer structure"]
impl crate::Writable for Fcfg0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FCFG0 to value 0x21"]
impl crate::Resettable for Fcfg0Spec {
    const RESET_VALUE: u32 = 0x21;
}
