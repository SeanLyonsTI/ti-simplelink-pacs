#[doc = "Register `DCOLDO0` reader"]
pub type R = crate::R<Dcoldo0Spec>;
#[doc = "Register `DCOLDO0` writer"]
pub type W = crate::W<Dcoldo0Spec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ctl {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Ctl> for bool {
    #[inline(always)]
    fn from(variant: Ctl) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `CTL` reader - Internal. Only to be used through TI provided API."]
pub type CtlR = crate::BitReader<Ctl>;
impl CtlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ctl {
        match self.bits {
            true => Ctl::En,
            false => Ctl::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Ctl::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Ctl::Dis
    }
}
#[doc = "Field `CTL` writer - Internal. Only to be used through TI provided API."]
pub type CtlW<'a, REG> = crate::BitWriter<'a, REG, Ctl>;
impl<'a, REG> CtlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Ctl::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypboth {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypboth> for bool {
    #[inline(always)]
    fn from(variant: Bypboth) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPBOTH` reader - Internal. Only to be used through TI provided API."]
pub type BypbothR = crate::BitReader<Bypboth>;
impl BypbothR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypboth {
        match self.bits {
            true => Bypboth::En,
            false => Bypboth::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypboth::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypboth::Dis
    }
}
#[doc = "Field `BYPBOTH` writer - Internal. Only to be used through TI provided API."]
pub type BypbothW<'a, REG> = crate::BitWriter<'a, REG, Bypboth>;
impl<'a, REG> BypbothW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypboth::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypboth::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bypfirst {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Bypfirst> for bool {
    #[inline(always)]
    fn from(variant: Bypfirst) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `BYPFIRST` reader - Internal. Only to be used through TI provided API."]
pub type BypfirstR = crate::BitReader<Bypfirst>;
impl BypfirstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bypfirst {
        match self.bits {
            true => Bypfirst::En,
            false => Bypfirst::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Bypfirst::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Bypfirst::Dis
    }
}
#[doc = "Field `BYPFIRST` writer - Internal. Only to be used through TI provided API."]
pub type BypfirstW<'a, REG> = crate::BitWriter<'a, REG, Bypfirst>;
impl<'a, REG> BypfirstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Bypfirst::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Bypfirst::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pdn {
    #[doc = "1: Internal. Only to be used through TI provided API."]
    En = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Pdn> for bool {
    #[inline(always)]
    fn from(variant: Pdn) -> Self {
        variant as u8 != 0
    }
}
#[doc = "Field `PDN` reader - Internal. Only to be used through TI provided API."]
pub type PdnR = crate::BitReader<Pdn>;
impl PdnR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Pdn {
        match self.bits {
            true => Pdn::En,
            false => Pdn::Dis,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_en(&self) -> bool {
        *self == Pdn::En
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Pdn::Dis
    }
}
#[doc = "Field `PDN` writer - Internal. Only to be used through TI provided API."]
pub type PdnW<'a, REG> = crate::BitWriter<'a, REG, Pdn>;
impl<'a, REG> PdnW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn en(self) -> &'a mut crate::W<REG> {
        self.variant(Pdn::En)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Pdn::Dis)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Firsttrim {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Ones = 15,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Firsttrim> for u8 {
    #[inline(always)]
    fn from(variant: Firsttrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Firsttrim {
    type Ux = u8;
}
impl crate::IsEnum for Firsttrim {}
#[doc = "Field `FIRSTTRIM` reader - Internal. Only to be used through TI provided API."]
pub type FirsttrimR = crate::FieldReader<Firsttrim>;
impl FirsttrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Firsttrim> {
        match self.bits {
            15 => Some(Firsttrim::Ones),
            0 => Some(Firsttrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Firsttrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Firsttrim::Zeros
    }
}
#[doc = "Field `FIRSTTRIM` writer - Internal. Only to be used through TI provided API."]
pub type FirsttrimW<'a, REG> = crate::FieldWriter<'a, REG, 4, Firsttrim>;
impl<'a, REG> FirsttrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Firsttrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Firsttrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Secondtrim {
    #[doc = "63: Internal. Only to be used through TI provided API."]
    Ones = 63,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Zeros = 0,
}
impl From<Secondtrim> for u8 {
    #[inline(always)]
    fn from(variant: Secondtrim) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Secondtrim {
    type Ux = u8;
}
impl crate::IsEnum for Secondtrim {}
#[doc = "Field `SECONDTRIM` reader - Internal. Only to be used through TI provided API."]
pub type SecondtrimR = crate::FieldReader<Secondtrim>;
impl SecondtrimR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Secondtrim> {
        match self.bits {
            63 => Some(Secondtrim::Ones),
            0 => Some(Secondtrim::Zeros),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_ones(&self) -> bool {
        *self == Secondtrim::Ones
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_zeros(&self) -> bool {
        *self == Secondtrim::Zeros
    }
}
#[doc = "Field `SECONDTRIM` writer - Internal. Only to be used through TI provided API."]
pub type SecondtrimW<'a, REG> = crate::FieldWriter<'a, REG, 6, Secondtrim>;
impl<'a, REG> SecondtrimW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ones(self) -> &'a mut crate::W<REG> {
        self.variant(Secondtrim::Ones)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn zeros(self) -> &'a mut crate::W<REG> {
        self.variant(Secondtrim::Zeros)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Itst {
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Both = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Second = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    First = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Dis = 0,
}
impl From<Itst> for u8 {
    #[inline(always)]
    fn from(variant: Itst) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Itst {
    type Ux = u8;
}
impl crate::IsEnum for Itst {}
#[doc = "Field `ITST` reader - Internal. Only to be used through TI provided API."]
pub type ItstR = crate::FieldReader<Itst>;
impl ItstR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Itst {
        match self.bits {
            3 => Itst::Both,
            2 => Itst::Second,
            1 => Itst::First,
            0 => Itst::Dis,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_both(&self) -> bool {
        *self == Itst::Both
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_second(&self) -> bool {
        *self == Itst::Second
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_first(&self) -> bool {
        *self == Itst::First
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_dis(&self) -> bool {
        *self == Itst::Dis
    }
}
#[doc = "Field `ITST` writer - Internal. Only to be used through TI provided API."]
pub type ItstW<'a, REG> = crate::FieldWriter<'a, REG, 2, Itst, crate::Safe>;
impl<'a, REG> ItstW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn both(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::Both)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn second(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::Second)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn first(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::First)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn dis(self) -> &'a mut crate::W<REG> {
        self.variant(Itst::Dis)
    }
}
impl R {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn ctl(&self) -> CtlR {
        CtlR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypboth(&self) -> BypbothR {
        BypbothR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bypfirst(&self) -> BypfirstR {
        BypfirstR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pdn(&self) -> PdnR {
        PdnR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn firsttrim(&self) -> FirsttrimR {
        FirsttrimR::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn secondtrim(&self) -> SecondtrimR {
        SecondtrimR::new(((self.bits >> 8) & 0x3f) as u8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn itst(&self) -> ItstR {
        ItstR::new(((self.bits >> 14) & 3) as u8)
    }
}
impl W {
    #[doc = "Bit 0 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn ctl(&mut self) -> CtlW<Dcoldo0Spec> {
        CtlW::new(self, 0)
    }
    #[doc = "Bit 1 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypboth(&mut self) -> BypbothW<Dcoldo0Spec> {
        BypbothW::new(self, 1)
    }
    #[doc = "Bit 2 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn bypfirst(&mut self) -> BypfirstW<Dcoldo0Spec> {
        BypfirstW::new(self, 2)
    }
    #[doc = "Bit 3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn pdn(&mut self) -> PdnW<Dcoldo0Spec> {
        PdnW::new(self, 3)
    }
    #[doc = "Bits 4:7 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn firsttrim(&mut self) -> FirsttrimW<Dcoldo0Spec> {
        FirsttrimW::new(self, 4)
    }
    #[doc = "Bits 8:13 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn secondtrim(&mut self) -> SecondtrimW<Dcoldo0Spec> {
        SecondtrimW::new(self, 8)
    }
    #[doc = "Bits 14:15 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn itst(&mut self) -> ItstW<Dcoldo0Spec> {
        ItstW::new(self, 14)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`dcoldo0::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`dcoldo0::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Dcoldo0Spec;
impl crate::RegisterSpec for Dcoldo0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dcoldo0::R`](R) reader structure"]
impl crate::Readable for Dcoldo0Spec {}
#[doc = "`write(|w| ..)` method takes [`dcoldo0::W`](W) writer structure"]
impl crate::Writable for Dcoldo0Spec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets DCOLDO0 to value 0"]
impl crate::Resettable for Dcoldo0Spec {
    const RESET_VALUE: u32 = 0;
}
