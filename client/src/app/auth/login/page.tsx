import Button from "@/components/ui/Button";
import React from "react";

export default function AuthLoginPage() {
  return (
    <section className="w-screen h-screen grid place-items-center">
      <div className="px-6 py-4 rounded-md shadow-xl">
        <div className="mb-4">
          <h1 className="text-center font-semibold text-xl">Login</h1>
          <span className="text-center font-semibold text-gray-700">Organize Your Online Business</span>
        </div>

        <div className="flex flex-col gap-4">
          <InputField type="email" label="Username" name="username" placeholder="example@email.com" required={true} />
          <InputField type="password" label="Password" name="password" placeholder="*** ***" required={true} />
        </div>

        <div className="flex items-center justify-center">
          <Button type="submit" text="Login" variant="primary" />
        </div>
      </div>
    </section>
  )
}