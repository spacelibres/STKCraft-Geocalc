import type { Metadata } from 'next';
import './style.css';
import './vi.css';
import {PresentationProvider} from '../components/Presentation';
export const metadata: Metadata = { title:'STKCraft · GeoCalc', description:'STKCraft GeoCalc: explore space geometry and time.', icons:{icon:'/albatross.svg'} };
export default function RootLayout({children}:{children:React.ReactNode}) {return <html lang="en"><body><PresentationProvider>{children}</PresentationProvider></body></html>;}
