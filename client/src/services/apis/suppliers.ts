import { Id } from "@/types/database";
import { ICreateReply, IReply, server } from "./app";

export interface ISupplierCreatePayload {
  name: string;
  phone?: string;
  email?: string;
  location?: string;
}

export interface ISupplierReply {
  id: Id;
  name: string;
  phone?: string;
  email?: string;
  location?: string;
}

export async function create_supplier_api(payload: ISupplierCreatePayload, token: string) {
  return await server.post(`/`).header("token", token).body(payload).execute<IReply<ICreateReply>>();
}

export async function get_all_suppliers_api(token: string) {
  return await server.get("/").header("token", token).execute<ISupplierReply[]>();
}
