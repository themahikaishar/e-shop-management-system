import { ICreateReply, IReply, server } from "./app";

export interface IOwnerCreatePayload {
  name: string;
  domain: string;
}

export interface IOwnerReply {
  name: string;
  domain: string;
}

export async function create_owner_api(payload: IOwnerCreatePayload, token: string) {
  return await server.post(`/`).header("token", token).body(payload).execute<IReply<ICreateReply>>();
}

export async function get_owner_api(token: string) {
  return await server.get("/").header("token", token).execute<IOwnerReply[]>();
}
