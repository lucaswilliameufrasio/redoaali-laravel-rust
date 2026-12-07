export type Listing<T> = { rows: T[]; next?: number };

export type Place = {
    id: number;
    name_place: string;
    address: string;
};

export type Address = Place & { type: string; lat?: number; lng?: number };

export type Product = {
    id: number;
    id_local: number;
    name_product: string;
    amount: number;
    datadisponivel: string;
    horarioinicial: string;
    horariofinal: string;
    pickup_instructions: string;
    name_place: string;
    address: string;
};

export type Pickup = {
    id: number;
    name_product: string;
    amount: number;
    name_place: string;
    address: string;
    pickup_from: string;
    pickup_until: string;
    pickup_instructions: string;
};

export type Offer = {
    id: number;
    name_product: string;
    amount: number;
    available_from: string;
    available_until: string;
    name_place: string;
    address: string;
    business_name: string;
};
