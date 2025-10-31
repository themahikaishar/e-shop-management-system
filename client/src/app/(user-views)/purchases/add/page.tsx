import Button from "@/components/ui/Button";
import { InputField } from "@/components/ui/InputField";
import React from "react";

export default function AddPurchasePage() {
  const [selectedProducts, setSelectedProducts] = React.useState([]);
  return (
    <section className="">
      <div className="">
        <div className="">
          <SelectField label="Supplier" name="supplier" id="supplier" required={true} />
        </div>
      </div>

      <div className="">
        {/* searching */}
        <div className="">
          {/* icon */}
          {/* input */}
          {/* button */}
          {/* suggestion */}
        </div>

        {/* selected products */}
        <div className="">
          {selectedProducts.map(product => (
            <div className=""><div />
          ))}
            </div>
      </div>

        <div className="">
          <Button text="Purchase Now" />
        </div>
    </section>
  )
}