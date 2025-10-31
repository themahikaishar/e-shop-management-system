import Button from "@/components/ui/Button";
import { InputField } from "@/components/ui/InputField";
import React from "react";

export default function AddProductPage() {
  return (
    <section className="">
      <form className="">
        <div className="">
          <ImageField label="Product Image" name="img" id="img" required={false} />
        </div>
        <div className="">
          <InputField label="Product Name" type="text" name="name" id="name" placeholder="Product One" required={true} />
          <InputField label="Barcode" type="text" name="barcode" id="barcode" placeholder="0001303" required={false} />
        </div>
        <div className="">
          <SelectField label="Category" name="category" id="category" placeholder="" required={false} />
          <SelectField label="Brand" name="brand" id="brand" placeholder="" required={false} />
        </div>
        <div className="">
          <CheckField label="Is Disabled" name="is_disabled" id="id_disabled" default="false" required={true} />
          <CheckField label="Is For Sale" name="is_for_sale" id="is_for_sale" default="true" required={true} />
        </div>

        <div className="">
          <Button type="submit" text="Add Product" />
        </div>
      </form>
    </section>
  )
}