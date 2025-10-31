export type FetcherMethod = "GET" | "POST" | "DELETE" | "PUT";

export class Fetcher {
  private base_url: string;
  private pathname: string;
  private method: FetcherMethod;
  private headers: Record<string, any>;

  public constructor(base_url: string) {
    this.base_url = base_url;
    this.pathname = "";
    this.method = "GET";
    this.headers = {};
  }

  public header(name: string, value: string) {
    this.headers[name] = value;
    
    return this;
  }

  public body(data: Record<string, any> | any) {
    this.headers["body"] = typeof data != "string" ? JSON.stringify(data) : data;
    
    return this;
  }

  public get(path: `/${string}`) {
    this.method = "GET";
    this.pathname = path;
    
    return this;
  }
  public post(path: `/${string}`) {
    this.method = "POST";
    this.pathname = path;
    
    return this;
  }
  public delete(path: `/${string}`) {
    this.method = "DELETE";
    this.pathname = path;
    
    return this;
  }
  public put(path: `/${string}`) {
    this.method = "PUT";
    this.pathname = path;
    
    return this;
  }


  public async execute<T>(): Promise<T> {
    return await fetch(`${this.base_url}${this.pathname}`, {
      headers: this.headers
    }) as T;
  }
}