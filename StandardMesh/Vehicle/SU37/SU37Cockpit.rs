subshader "SU37_cockpit_Material0" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular true;
	materialDiffuse 1 1 1;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	envmap true;
	twosided false;	
	transparent true;
	depthWrite false;
	texture "texture/vehicle/SU37/SU37canopyalpha";
}
subshader "SU37_cockpit_Material1" "StandardMesh/Default"
{
	lighting false;
	blendSrc sourceAlpha; 
	blendDest one;
	twosided true;	
	transparent true;
	depthWrite false;
	alphaTestRef 0.7;	
	texture "texture/vehicle/SU37/SU37cockpit";
}
subshader "SU37_cockpit_Material2" "StandardMesh/Default"
{
	lighting true;
	lightingSpecular false;
	materialDiffuse 1 1 1;
	materialSpecular 0.156863 0.156863 0.156863;
	materialSpecularPower 0.5;
	envmap true;
	twosided true;	
	transparent false;
	texture "texture/vehicle/SU37/SU37cockpit";
}
