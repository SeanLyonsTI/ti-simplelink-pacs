#[doc = "Register `FIFOWRCTRL` reader"]
pub type R = crate::R<FifowrctrlSpec>;
#[doc = "Register `FIFOWRCTRL` writer"]
pub type W = crate::W<FifowrctrlSpec>;
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Wordszwr {
    #[doc = "15: Internal. Only to be used through TI provided API."]
    Bits16 = 15,
    #[doc = "14: Internal. Only to be used through TI provided API."]
    Bits15 = 14,
    #[doc = "13: Internal. Only to be used through TI provided API."]
    Bits14 = 13,
    #[doc = "12: Internal. Only to be used through TI provided API."]
    Bits13 = 12,
    #[doc = "11: Internal. Only to be used through TI provided API."]
    Bits12 = 11,
    #[doc = "10: Internal. Only to be used through TI provided API."]
    Bits11 = 10,
    #[doc = "9: Internal. Only to be used through TI provided API."]
    Bits10 = 9,
    #[doc = "8: Internal. Only to be used through TI provided API."]
    Bits9 = 8,
    #[doc = "7: Internal. Only to be used through TI provided API."]
    Bits8 = 7,
    #[doc = "6: Internal. Only to be used through TI provided API."]
    Bits7 = 6,
    #[doc = "5: Internal. Only to be used through TI provided API."]
    Bits6 = 5,
    #[doc = "4: Internal. Only to be used through TI provided API."]
    Bits5 = 4,
    #[doc = "3: Internal. Only to be used through TI provided API."]
    Bits4 = 3,
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Bits3 = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Bits2 = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Bits1 = 0,
}
impl From<Wordszwr> for u8 {
    #[inline(always)]
    fn from(variant: Wordszwr) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Wordszwr {
    type Ux = u8;
}
impl crate::IsEnum for Wordszwr {}
#[doc = "Field `WORDSZWR` reader - Internal. Only to be used through TI provided API."]
pub type WordszwrR = crate::FieldReader<Wordszwr>;
impl WordszwrR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Wordszwr {
        match self.bits {
            15 => Wordszwr::Bits16,
            14 => Wordszwr::Bits15,
            13 => Wordszwr::Bits14,
            12 => Wordszwr::Bits13,
            11 => Wordszwr::Bits12,
            10 => Wordszwr::Bits11,
            9 => Wordszwr::Bits10,
            8 => Wordszwr::Bits9,
            7 => Wordszwr::Bits8,
            6 => Wordszwr::Bits7,
            5 => Wordszwr::Bits6,
            4 => Wordszwr::Bits5,
            3 => Wordszwr::Bits4,
            2 => Wordszwr::Bits3,
            1 => Wordszwr::Bits2,
            0 => Wordszwr::Bits1,
            _ => unreachable!(),
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits16(&self) -> bool {
        *self == Wordszwr::Bits16
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits15(&self) -> bool {
        *self == Wordszwr::Bits15
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits14(&self) -> bool {
        *self == Wordszwr::Bits14
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits13(&self) -> bool {
        *self == Wordszwr::Bits13
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits12(&self) -> bool {
        *self == Wordszwr::Bits12
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits11(&self) -> bool {
        *self == Wordszwr::Bits11
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits10(&self) -> bool {
        *self == Wordszwr::Bits10
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits9(&self) -> bool {
        *self == Wordszwr::Bits9
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits8(&self) -> bool {
        *self == Wordszwr::Bits8
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits7(&self) -> bool {
        *self == Wordszwr::Bits7
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits6(&self) -> bool {
        *self == Wordszwr::Bits6
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits5(&self) -> bool {
        *self == Wordszwr::Bits5
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits4(&self) -> bool {
        *self == Wordszwr::Bits4
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits3(&self) -> bool {
        *self == Wordszwr::Bits3
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits2(&self) -> bool {
        *self == Wordszwr::Bits2
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_bits1(&self) -> bool {
        *self == Wordszwr::Bits1
    }
}
#[doc = "Field `WORDSZWR` writer - Internal. Only to be used through TI provided API."]
pub type WordszwrW<'a, REG> = crate::FieldWriter<'a, REG, 4, Wordszwr, crate::Safe>;
impl<'a, REG> WordszwrW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits16(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits16)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits15(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits15)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits14(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits14)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits13(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits13)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits12(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits12)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits11(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits11)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits10(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits10)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits9(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits9)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits8(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits8)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits7(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits7)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits6(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits6)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits5(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits5)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits4(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits4)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits3(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits3)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits2(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits2)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn bits1(self) -> &'a mut crate::W<REG> {
        self.variant(Wordszwr::Bits1)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nValue on reset: 0"]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Fifowrport {
    #[doc = "2: Internal. Only to be used through TI provided API."]
    Pbe = 2,
    #[doc = "1: Internal. Only to be used through TI provided API."]
    Modem = 1,
    #[doc = "0: Internal. Only to be used through TI provided API."]
    Mdmfifowr = 0,
}
impl From<Fifowrport> for u8 {
    #[inline(always)]
    fn from(variant: Fifowrport) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Fifowrport {
    type Ux = u8;
}
impl crate::IsEnum for Fifowrport {}
#[doc = "Field `FIFOWRPORT` reader - Internal. Only to be used through TI provided API."]
pub type FifowrportR = crate::FieldReader<Fifowrport>;
impl FifowrportR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Fifowrport> {
        match self.bits {
            2 => Some(Fifowrport::Pbe),
            1 => Some(Fifowrport::Modem),
            0 => Some(Fifowrport::Mdmfifowr),
            _ => None,
        }
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_pbe(&self) -> bool {
        *self == Fifowrport::Pbe
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_modem(&self) -> bool {
        *self == Fifowrport::Modem
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn is_mdmfifowr(&self) -> bool {
        *self == Fifowrport::Mdmfifowr
    }
}
#[doc = "Field `FIFOWRPORT` writer - Internal. Only to be used through TI provided API."]
pub type FifowrportW<'a, REG> = crate::FieldWriter<'a, REG, 2, Fifowrport>;
impl<'a, REG> FifowrportW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn pbe(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowrport::Pbe)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn modem(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowrport::Modem)
    }
    #[doc = "Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn mdmfifowr(self) -> &'a mut crate::W<REG> {
        self.variant(Fifowrport::Mdmfifowr)
    }
}
impl R {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn wordszwr(&self) -> WordszwrR {
        WordszwrR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    pub fn fifowrport(&self) -> FifowrportR {
        FifowrportR::new(((self.bits >> 4) & 3) as u8)
    }
}
impl W {
    #[doc = "Bits 0:3 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn wordszwr(&mut self) -> WordszwrW<FifowrctrlSpec> {
        WordszwrW::new(self, 0)
    }
    #[doc = "Bits 4:5 - Internal. Only to be used through TI provided API."]
    #[inline(always)]
    #[must_use]
    pub fn fifowrport(&mut self) -> FifowrportW<FifowrctrlSpec> {
        FifowrportW::new(self, 4)
    }
}
#[doc = "Internal. Only to be used through TI provided API.\n\nYou can [`read`](crate::generic::Reg::read) this register and get [`fifowrctrl::R`](R).  You can [`reset`](crate::generic::Reg::reset), [`write`](crate::generic::Reg::write), [`write_with_zero`](crate::generic::Reg::write_with_zero) this register using [`fifowrctrl::W`](W). You can also [`modify`](crate::generic::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct FifowrctrlSpec;
impl crate::RegisterSpec for FifowrctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`fifowrctrl::R`](R) reader structure"]
impl crate::Readable for FifowrctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`fifowrctrl::W`](W) writer structure"]
impl crate::Writable for FifowrctrlSpec {
    type Safety = crate::Unsafe;
    const ZERO_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0;
}
#[doc = "`reset()` method sets FIFOWRCTRL to value 0"]
impl crate::Resettable for FifowrctrlSpec {
    const RESET_VALUE: u32 = 0;
}
